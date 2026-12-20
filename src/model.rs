use serde::{Deserialize, Serialize};
use std::path::PathBuf;

pub type Result<T> = std::result::Result<T, Error>;

/// Safe to expose to the caller. Never carry OS messages, paths or SQL text.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Error {
    InvalidRequest,
    TooLarge,
    Forbidden,
    StaleCursor,
    Busy,
    Cancelled,
    StorageUnavailable,
    AccessDenied,
    Locked,
    Missing,
    Disconnected,
    Unsupported,
    Reparse,
    Offline,
    Excluded,
    Changed,
    Io,
}

impl From<rusqlite::Error> for Error {
    fn from(_: rusqlite::Error) -> Self {
        Self::StorageUnavailable
    }
}

impl From<tokio::task::JoinError> for Error {
    fn from(_: tokio::task::JoinError) -> Self {
        Self::Io
    }
}

/// Supplied by the trusted native host, never deserialized from a client.
#[derive(Clone, Default)]
pub struct Preferences {
    pub revision: u64,
    pub include_hidden: bool,
    pub include_system: bool,
    /// Exact native component paths relative to the selected directory.
    pub exclude: Vec<PathBuf>,
}

#[derive(Clone, Copy, Debug, Deserialize, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum Hint {
    #[default]
    Refresh,
    Changed,
    Gap,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Stage {
    Queued,
    Running,
    Publishing,
    Cancelling,
    Completed,
    Cancelled,
    Failed,
}

impl Stage {
    pub fn terminal(self) -> bool {
        matches!(self, Self::Completed | Self::Cancelled | Self::Failed)
    }
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Progress {
    pub v: u8,
    pub job_id: String,
    pub seq: String,
    pub stage: Stage,
    pub seen: String,
    pub bytes: String,
    pub skipped: String,
    pub errors: String,
    pub outcome: Option<Stage>,
    pub coverage: Option<&'static str>,
    pub generation: Option<String>,
    pub error: Option<Error>,
}
