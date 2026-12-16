# Renzu Grid architecture

**Proposal for review.** A single logical coordinator owns project metadata, workflow
progress and accepted results. Input adapters supply bytes. People and services
perform work. Storage adapters retain bytes. A coordinator can live in the same
process as its adapters or serve remote clients.

The Rust crate contains records, traits and two unimplemented domain methods.
The rules below describe obligations for future implementations. The examples
construct data only.

## Component boundaries

```text
  Camera adapter    Importer    Editor client    Worker    Publisher
         |             |              |             |          |
         +-------------+--------------+-------------+----------+
                                      |
                  Configuration / Media / Runs / Tasks
                                      |
                       Logical Grid coordinator
                    /                 |                \
          Asset catalog        Workflow and claims     Placement
                    \                 /                    |
                   Shared metadata boundary           ObjectStore(s)
```

| Module | Responsibility |
| --- | --- |
| `id` | Separate identities for assets, file versions, tasks, claims and other records. The coordinator assigns globally unique record IDs. Stage names are local to a workflow. |
| `media` | Describe logical assets, immutable artifacts, provenance and how to attach new results. |
| `workflow` | Define project policy, stages, routing, reports and runs. Validation and route choice can be tested independently of persistence. |
| `task` | Describe a unit of work, its exact inputs, assignment, lease and result. |
| `api` | Provide caller-scoped application interfaces. Each adapter uses the subset it needs. |
| `storage` | Select a provider and create, read or retire immutable objects. Provider keys stay inside Grid. |

One library keeps these contracts easy to review together. Separate deployment,
release cycles or dependencies would justify extracting adapter crates later.
Rust traits describe calls inside a process. Remote adapters can translate those
calls and streams into a transport of their choice. No Rust binary plugin ABI,
wire schema, async runtime or shared filesystem is assumed.

## Walkthrough on one computer

1. Configure a project with one provider pointing at the external SSD. Enable
   automatic starts if every upload should enter the workflow. For manual
   selection, leave this off.
2. A camera receiver or card importer calls `Media::stage` with a description
   and a byte stream. It calls `ingest` after staging succeeds. The response
   identifies a new asset, its original artifact and any automatically started run.
3. A tablet application pages through `assets`, inspects artifact descriptions
   and opens the desired versions. For manual selection it calls `Runs::start`
   once per selected photograph. Passing several IDs in **one** start requests
   one combined job.
4. A worker finds eligible tasks, claims one and opens its input artifact IDs.
   It processes the RAW externally, stages a JPEG and completes the task with
   `OutputTarget::Existing` pointing to the photograph. Grid appends a new
   artifact. The RAW keeps its ID and bytes.
5. The photographer claims a review task and approves or requests changes.
   A change request sends the comment to a fresh processing task. The previous
   JPEG and vote remain in the history. Approval can end the run or route the
   approved version to a publisher. A tablet can download that version by ID.

The same actor can import, select and review. A second installation can assign
these activities to different roles. A role is a project eligibility rule and
an assignment narrows the eligible pool to one actor. Authentication and role
membership management are outside this proposal.

### A workflow with a review loop

The following definition always gives the processor the original run inputs.
The reviewer receives the most recent result. An explicit rejection ends the run
without triggering delivery.

```rust
use std::num::NonZeroU32;
use renzu_grid::id::{StageId, WorkflowId};
use renzu_grid::workflow::*;

let process = StageId("process".into());
let review = StageId("review".into());
let workflow = Workflow {
    id: WorkflowId("event-v1".into()),
    entry: process.clone(),
    stages: [
        (process.clone(), Stage {
            action: Action::Work { operation: "develop".into() },
            required_role: None,
            inputs: vec![Input { source: Source::RunInputs, role: None }],
            routes: vec![Route {
                when: Condition::Always,
                to: Destination::Stage(review.clone()),
            }],
        }),
        (review, Stage {
            action: Action::Review { approvals: NonZeroU32::MIN },
            required_role: Some("editor".into()),
            inputs: vec![Input { source: Source::Incoming, role: None }],
            routes: vec![
                Route {
                    when: Condition::Review(Decision::RequestChanges),
                    to: Destination::Stage(process),
                },
                Route { when: Condition::Always, to: Destination::End },
            ],
        }),
    ].into(),
};
```

A finished run means its route ended. **Approval applies to the exact reviewed
artifacts.** Clients consult the decision history or consume an explicit
delivery task. Picking the newest JPEG or treating every finished run as
approved would also expose rejected work.

## Workflow semantics

Publishing validates the entry, destinations, nonempty parallel groups, input
bindings and route coverage. Publishing a change creates a new workflow ID.
Each run pins the project's revision at start. Later configuration changes leave
active runs untouched.

- Each arrival at a stage creates a visit. Work creates one task. A review
  creates one voting task per required approval. A participant can vote once
  per visit. A request for changes or rejection resolves the visit immediately
  and cancels outstanding votes. Approval requires the full count. A later
  visit starts a fresh count. Separate stages can require editor and client approval.
- At entry, incoming artifacts are the run inputs. Resolve input bindings in
  order, filter by role and keep the first occurrence of each ID. Results become
  incoming artifacts for the next stage. A fileless step passes through its
  resolved inputs. A retouch stage can request both originals and current results.
- Match the first applicable route against the work outcome, reported facts or
  aggregate review decision. Use a final unconditional route for open-ended
  outcomes. Selection can report a choice without producing a file. Delivery
  can report a receipt. Operation names and facts are agreed by the workflow
  author and participants.
- A parallel destination starts all listed branches with the same incoming
  artifacts. Each task's `Visit` records the originating fork visit and branch
  index when it belongs to a parallel group.
  Each branch ends at its own `End`. After every branch finishes, resume once
  at `then` with results in branch order. Nested groups resume their enclosing
  branch. A loop creates a new fork visit so an old completion cannot satisfy a
  later join. A blocked branch holds its join while unrelated work continues.

For example, the following route can follow a selection stage. Each processing
branch would end with `Destination::End`.

```rust
use renzu_grid::id::StageId;
use renzu_grid::workflow::{Condition, Destination, Route};

let selected = Route {
    when: Condition::FactEquals { key: "selected".into(), value: "yes".into() },
    to: Destination::Parallel {
        branches: vec![StageId("preview".into()), StageId("color".into())],
        then: StageId("review".into()),
    },
};
```

## Claims, retries and cancellation

The coordinator checks project membership, stage role and assignment on claim.
Workers can filter listed actions by operation. They need no permanent
registration. A task stays ready when no matching worker is online.

| Event | Required behavior |
| --- | --- |
| Assign or unassign | Change the restriction on ready work. A listing never reserves a task. |
| Claim | Atomically move ready work to claimed, increment the attempt and issue a unique lease. Only one claimant wins. |
| Renew | Extend a live lease for its owner using coordinator time. Long human sessions can renew too. |
| Release or expiry | Invalidate the lease and return work to ready. An explicit assignment remains until changed. |
| Fail | Record a reason and pause the task. An explicit retry returns it to ready. |
| Cancel a task | Invalidate any lease and pause that visit. Retry is possible while the visit remains open. |
| Cancel a run | Close all open visits, cancel outstanding tasks and preserve accepted results. |
| Complete | Check the live owner, report kind, input and output project, and staged upload ownership. Accept the result once. |

An expired or superseded lease cannot publish a result. Retrying an identical,
already accepted completion with the same lease returns the recorded result.
Conflicting submissions fail. A retry after a failure uses the same task and
input IDs. Editorial rework creates a **new task** with the change request,
preserving who reviewed which version.

Processing can happen more than once after a timeout. A publisher with external
side effects should use the task ID for deduplication. Grid cannot guarantee a
single external publication if a worker disappears after publishing.

## Catalog, storage and lineage

An upload belongs to one caller and project. Placement selects a configured
provider before writing. The catalog saves the provider and object key together.
A later placement change affects new uploads. This accommodates a single local
directory or separate providers for originals, previews and final files.

A successful write leaves private bytes and a `StagedUpload` record. Ingest
consumes the upload once and
replays the original receipt on a repeated call. For work, completion consumes
all output groups together. Every group targets one existing project asset or
creates a new one. Each artifact points back to its producing task, which
records the exact input artifact IDs. This supports many-to-many lineage even
when no output belongs to a source asset.

For example, one run can take clips from several videographers. A worker could
submit a new composition with two artifacts as follows.

```rust
use renzu_grid::id::UploadId;
use renzu_grid::media::{Output, OutputTarget};
use renzu_grid::task::Completion;
use renzu_grid::workflow::Report;

let composition = Completion {
    report: Report::Work { outcome: "ready".into(), facts: Default::default() },
    outputs: vec![Output {
        target: OutputTarget::NewAsset,
        uploads: vec![UploadId("master".into()), UploadId("poster".into())],
    }],
};
```

Only submitted files need storage. Retention can protect originals and final
JPEGs while allowing temporary previews to be retired. An active dependency
pins its bytes. Retirement preserves history and makes subsequent opens return
`ContentRetired`. A disconnected drive is temporarily unavailable, never evidence
of retirement. Abandoned staged objects need separate cleanup.

## Standalone and distributed consistency

Start with one coordinator and one local metadata store. A larger installation
can add remote workers and providers independently. Multiple coordinator
instances must agree on one authoritative ordering for each contested update.

The metadata boundary must support conditional claims and atomic publication.
A completion commits the lease check, consumed uploads, artifact bindings,
task report and durable responsibility for the next transition together.
Advancement must be repeatable without duplicating visits or completing a join
twice. A manual start uses a caller-scoped request ID for safe retries.
Ingest and its optional automatic start share the same consistency requirement.

Keep large byte transfers outside this boundary. A crash before publication
can leave an unreferenced object. A crash after publication must leave enough
information to recover the accepted result. A future metadata adapter must
meet these guarantees across the catalog and work queue. Splitting them into
independent repositories now would obscure that requirement.

## Decisions to discuss before implementation

| Question | Proposed starting point and trade-off |
| --- | --- |
| How should operations declare compatible inputs, outputs and facts? | Open names keep integration simple. Versioned schemas would catch mismatches before an event. |
| Which workflow patterns are essential? | Ordered conditions and structured all-branch joins avoid ambiguous merges. Optional branches, partial success and deadlines need explicit rules. |
| How should offline workers recover? | Renewable leases support both people and services. Agree on expiry, retry limits, reassignment and whether late human work can be salvaged separately. |
| How much history must survive? | Keep accepted tasks and votes. Detailed attempt logs, metadata revisions and per-output subsets of source lineage add storage and audit costs. |
| Who may open or retire an artifact? | Decide project permissions, protection of originals, retention windows and approval revocation before exposing downloads. |
| What should the first deployment guarantee? | Start with one authority. Decide durability, disconnected-volume behavior and failover requirements before choosing a metadata engine. |
| How should large files and live browsing work? | Blocking streams and paged lists keep the initial signatures small. Resumable transfers, direct provider access, change feeds and async calls may warrant additional interfaces. |
