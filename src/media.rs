//! Logical media records visible to applications. No paths or provider keys.

use std::collections::BTreeMap;
use std::time::SystemTime;

use crate::id::{ActorId, ArtifactId, AssetId, ProjectId, TaskId, UploadId};

/// An intentionally small interchange vocabulary. Rich sidecars can be artifacts.
pub type Metadata = BTreeMap<String, String>;

/// Stable identity of a photograph, clip or composition within a project.
#[derive(Clone, Debug)]
pub struct Asset {
    pub id: AssetId,
    pub project: ProjectId,
    pub artifacts: Vec<ArtifactId>,
}

/// Supplied before staging so placement can depend on the intended use.
#[derive(Clone, Debug)]
pub struct ArtifactInfo {
    /// Project vocabulary, e.g. "original", "preview", "master" or "delivery".
    pub role: String,
    pub media_type: String,
    pub filename: Option<String>,
    pub metadata: Metadata,
}

/// One immutable version. Retiring bytes preserves the record and lineage.
#[derive(Clone, Debug)]
pub struct Artifact {
    pub id: ArtifactId,
    pub asset: AssetId,
    pub info: ArtifactInfo,
    pub origin: Origin,
    pub created_at: SystemTime,
    pub content: ContentState,
}

#[derive(Clone, Debug)]
pub enum ContentState {
    Retained,
    Retired,
}

#[derive(Clone, Debug)]
pub enum Origin {
    Ingested {
        by: ActorId,
    },
    /// The task records the exact input versions and the completing actor.
    Produced {
        task: TaskId,
    },
}

/// Files grouped under one target become artifacts of the same asset.
#[derive(Clone, Debug)]
pub struct Output {
    pub target: OutputTarget,
    pub uploads: Vec<UploadId>,
}

#[derive(Clone, Debug)]
pub enum OutputTarget {
    /// Add versions without changing existing artifacts.
    Existing(AssetId),
    /// Create a distinct work, for example a highlight reel from several clips.
    NewAsset,
}
