//! A person and a service use the same work contract.

use std::time::SystemTime;

use crate::id::{ActorId, ArtifactId, LeaseId, ProjectId, RunId, TaskId};
use crate::media::Output;
use crate::workflow::{Action, Report, Visit};

#[derive(Clone, Debug)]
pub struct Task {
    pub id: TaskId,
    pub project: ProjectId,
    pub run: RunId,
    pub visit: Visit,
    pub action: Action,
    pub inputs: Vec<ArtifactId>,
    pub instructions: Option<String>,
    /// Pin to a participant or leave in the eligible pool.
    pub assignee: Option<ActorId>,
    pub attempt: u32,
    pub state: TaskState,
}

#[derive(Clone, Debug)]
pub enum TaskState {
    Ready,
    Claimed {
        by: ActorId,
        expires_at: SystemTime,
    },
    Failed {
        reason: String,
    },
    Completed {
        by: ActorId,
        at: SystemTime,
        report: Report,
        outputs: Vec<ArtifactId>,
    },
    Cancelled {
        reason: String,
    },
}

/// Only the successful claimant receives this handle. Each claim gets a fresh ID.
#[derive(Clone, Debug)]
pub struct Claim {
    pub task: Task,
    pub lease: LeaseId,
}

#[derive(Clone, Debug)]
pub struct Completion {
    pub report: Report,
    /// May be empty for selection, metadata-only work or publication.
    /// Review votes must have no uploads.
    pub outputs: Vec<Output>,
}
