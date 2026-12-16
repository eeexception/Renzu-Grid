//! Project configuration, immutable workflow definitions and individual runs.

use std::collections::BTreeMap;
use std::num::NonZeroU32;

use crate::id::{ActorId, ArtifactId, ProjectId, RunId, StageId, VisitId, WorkflowId};
use crate::media::Metadata;

#[derive(Clone, Debug)]
pub struct Project {
    pub id: ProjectId,
    pub workflow: WorkflowId,
    /// Manual starts with a selection of artifacts are always available.
    pub start_on_ingest: bool,
}

/// A published ID identifies one immutable revision. Stage IDs are local to it.
#[derive(Clone, Debug)]
pub struct Workflow {
    pub id: WorkflowId,
    pub entry: StageId,
    pub stages: BTreeMap<StageId, Stage>,
}

#[derive(Clone, Debug)]
pub struct WorkflowError {
    pub stage: StageId,
    pub message: String,
}

impl Workflow {
    /// Check references, branch structure and route coverage before publishing.
    /// Cycles through work or review stages are intentional.
    pub fn validate(&self) -> Result<(), WorkflowError> {
        todo!("validate workflow definition")
    }
}

#[derive(Clone, Debug)]
pub struct Stage {
    pub action: Action,
    /// None allows any eligible project participant.
    pub required_role: Option<String>,
    pub inputs: Vec<Input>,
    /// First matching route wins. Use an explicit parallel destination to fan out.
    pub routes: Vec<Route>,
}

impl Stage {
    /// Resolve one visit from accepted reports by distinct participants.
    /// None means more votes are needed. The coordinator owns visit identity,
    /// claim checks and branch synchronization.
    pub fn resolve(&self, _reports: &[Report]) -> Result<Option<&Destination>, String> {
        todo!("evaluate the approval requirement and ordered routes")
    }
}

#[derive(Clone, Debug)]
pub enum Action {
    /// Open operation name shared by clients and workers, including delivery.
    Work { operation: String },
    /// One vote per distinct actor for this visit to the stage.
    Review { approvals: NonZeroU32 },
}

#[derive(Clone, Debug)]
pub enum Report {
    Work {
        outcome: String,
        facts: Metadata,
    },
    Review {
        decision: Decision,
        comment: Option<String>,
    },
}

#[derive(Clone, Debug)]
pub struct Input {
    pub source: Source,
    /// None selects all roles from the source.
    pub role: Option<String>,
}

#[derive(Clone, Debug)]
pub enum Source {
    RunInputs,
    /// Previous outputs, or the inputs passed through a fileless step.
    Incoming,
}

#[derive(Clone, Debug)]
pub struct Route {
    pub when: Condition,
    pub to: Destination,
}

#[derive(Clone, Debug)]
pub enum Condition {
    Outcome(String),
    FactEquals { key: String, value: String },
    Review(Decision),
    Always,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Decision {
    Approve,
    RequestChanges,
    Reject,
}

#[derive(Clone, Debug)]
pub enum Destination {
    /// May revisit an earlier stage, creating a fresh visit and new tasks.
    Stage(StageId),
    /// Each branch runs until End. Resume once with the combined branch results.
    Parallel {
        branches: Vec<StageId>,
        then: StageId,
    },
    /// Ends the innermost branch, or the entire run outside a parallel group.
    End,
}

/// One arrival at a stage. All tasks for the same review share the visit.
#[derive(Clone, Debug)]
pub struct Visit {
    pub id: VisitId,
    pub stage: StageId,
    /// Innermost parallel group, absent for sequential work.
    pub branch: Option<Branch>,
}

/// A branch keeps this identity across stage transitions until its End.
/// The fork visit itself identifies the enclosing branch for nested groups.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Branch {
    pub fork: VisitId,
    /// Zero-based position in the parallel destination's ordered branches.
    pub index: u32,
}

#[derive(Clone, Debug)]
pub struct Run {
    pub id: RunId,
    pub project: ProjectId,
    pub workflow: WorkflowId,
    pub started_by: ActorId,
    pub inputs: Vec<ArtifactId>,
    pub instructions: Option<String>,
    pub state: RunState,
}

#[derive(Clone, Debug)]
pub enum RunState {
    /// Includes runs awaiting a participant or intervention after a failed task.
    Active,
    Finished,
    Cancelled,
}
