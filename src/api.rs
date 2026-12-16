//! Application boundary for input adapters, clients, workers and publishers.
//! Each handle acts for one participant. How the caller is identified is external.

use std::io::Read;
use std::time::SystemTime;

use crate::id::{
    ActorId, ArtifactId, AssetId, LeaseId, ProjectId, RequestId, RunId, TaskId, UploadId,
    WorkflowId,
};
use crate::media::{Artifact, ArtifactInfo, Asset};
use crate::task::{Claim, Completion, Task};
use crate::workflow::{Project, Run, Workflow};

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Clone, Debug)]
pub enum Error {
    Invalid(String),
    NotFound,
    Forbidden,
    Conflict,
    StaleLease,
    ContentRetired,
    Unavailable,
}

/// List cursors are opaque and scoped to the same caller and query.
#[derive(Clone, Debug)]
pub struct Page<T> {
    pub items: Vec<T>,
    pub next: Option<String>,
}

pub trait Configuration {
    fn publish(&self, workflow: Workflow) -> Result<()>;
    fn workflow(&self, id: &WorkflowId) -> Result<Workflow>;
    fn configure(&self, project: Project) -> Result<()>;
    fn project(&self, id: &ProjectId) -> Result<Project>;
}

/// Input adapters and workers share staging. Staged bytes are invisible to readers.
pub trait Media {
    fn stage(
        &self,
        project: &ProjectId,
        info: ArtifactInfo,
        content: &mut dyn Read,
    ) -> Result<UploadId>;

    /// Consume a staged original once. May also start the project's workflow.
    fn ingest(&self, upload: &UploadId) -> Result<Ingested>;
    fn assets(&self, project: &ProjectId, cursor: Option<&str>) -> Result<Page<Asset>>;
    fn asset(&self, id: &AssetId) -> Result<Asset>;
    fn artifact(&self, id: &ArtifactId) -> Result<Artifact>;
    fn open(&self, id: &ArtifactId) -> Result<Box<dyn Read + Send>>;
    /// Retire only unpinned bytes permitted by the project's retention policy.
    fn retire(&self, id: &ArtifactId) -> Result<()>;
}

#[derive(Clone, Debug)]
pub struct Ingested {
    pub asset: AssetId,
    pub original: ArtifactId,
    pub run: Option<RunId>,
}

pub trait Runs {
    /// Repeating the same request must resolve to the same run.
    fn start(
        &self,
        request: RequestId,
        project: &ProjectId,
        inputs: Vec<ArtifactId>,
        instructions: Option<String>,
    ) -> Result<RunId>;
    fn run(&self, id: &RunId) -> Result<Run>;
    fn runs(&self, project: &ProjectId, cursor: Option<&str>) -> Result<Page<Run>>;
    /// Includes prior visits, decisions and cancelled tasks.
    fn history(&self, run: &RunId) -> Result<Vec<Task>>;
    fn cancel(&self, run: &RunId, reason: String) -> Result<()>;
}

pub trait Tasks {
    /// Eligible, ready work. A listing reserves nothing.
    fn available(&self, project: &ProjectId, cursor: Option<&str>) -> Result<Page<Task>>;
    fn task(&self, id: &TaskId) -> Result<Task>;
    fn assign(&self, task: &TaskId, to: Option<ActorId>) -> Result<()>;
    /// Atomically reserve a ready task for the caller.
    fn claim(&self, task: &TaskId) -> Result<Claim>;
    fn renew(&self, lease: &LeaseId) -> Result<SystemTime>;
    fn release(&self, lease: &LeaseId) -> Result<()>;
    /// Publish outputs, record the report and accept completion together.
    fn complete(&self, lease: &LeaseId, completion: Completion) -> Result<Task>;
    fn fail(&self, lease: &LeaseId, reason: String) -> Result<()>;
    /// Withdraw outstanding work and invalidate its lease without advancing the visit.
    fn cancel_task(&self, task: &TaskId, reason: String) -> Result<()>;
    /// Reopen failed or withdrawn work only while its visit is still pending.
    fn retry(&self, task: &TaskId) -> Result<()>;
}
