//! Opaque identities. The representation implies no generation scheme or wire format.

macro_rules! ids {
    ($($name:ident),+ $(,)?) => {
        $(
            #[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
            pub struct $name(pub String);
        )+
    };
}

ids!(
    ActorId, ProjectId, AssetId, ArtifactId, UploadId, WorkflowId, StageId, RunId, VisitId, TaskId,
    LeaseId, RequestId,
);
