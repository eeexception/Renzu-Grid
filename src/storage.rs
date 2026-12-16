//! Internal adapter contracts. The coordinator retains the original binding
//! even when the default placement for future uploads changes.

use std::io::Read;

use crate::id::{ActorId, ProjectId, UploadId};
use crate::media::ArtifactInfo;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ProviderId(pub String);

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ObjectKey(pub String);

/// Private catalog binding for a staged upload or a retained artifact.
#[derive(Clone, Debug)]
pub struct Location {
    pub provider: ProviderId,
    pub key: ObjectKey,
}

/// A successful write awaiting ingest or task completion. Only the upload ID
/// crosses the application boundary. Publication reuses the recorded location.
#[derive(Clone, Debug)]
pub struct StagedUpload {
    pub id: UploadId,
    pub owner: ActorId,
    pub project: ProjectId,
    pub info: ArtifactInfo,
    pub location: Location,
}

#[derive(Clone, Debug)]
pub enum StorageError {
    Missing,
    AlreadyExists,
    Unavailable,
    Invalid(String),
}

pub trait Placement {
    fn select(&self, project: &ProjectId, info: &ArtifactInfo) -> Result<ProviderId, StorageError>;
}

/// One configured backend. Keys are opaque outside that backend.
pub trait ObjectStore {
    /// Create only. An existing object must never be overwritten.
    fn create(&self, key: &ObjectKey, content: &mut dyn Read) -> Result<(), StorageError>;
    fn open(&self, key: &ObjectKey) -> Result<Box<dyn Read + Send>, StorageError>;
    /// For abandoned uploads or explicitly retired content.
    fn remove(&self, key: &ObjectKey) -> Result<(), StorageError>;
}
