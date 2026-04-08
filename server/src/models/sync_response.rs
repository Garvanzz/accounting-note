use serde::{Deserialize, Serialize};
use super::sync_request::SyncRecord;
use super::conflict::Conflict;

/// Response to POST /sync/push.
#[derive(Debug, Serialize, Deserialize)]
pub struct PushResponse {
    /// IDs of records that were accepted and applied.
    pub applied_changes: Vec<String>,
    /// Detected conflicts — server sends both versions; client must resolve.
    pub conflicts: Vec<Conflict>,
    /// Server timestamp at the time of processing.
    pub server_checkpoint: String,
    /// Cursor for the client to use on the next pull.
    pub next_cursor: String,
}

/// Response to GET /sync/pull.
#[derive(Debug, Serialize, Deserialize)]
pub struct PullResponse {
    pub records:     Vec<SyncRecord>,
    pub next_cursor: String,
    pub has_more:    bool,
}

/// Response to POST /backup/export.
#[derive(Debug, Serialize, Deserialize)]
pub struct BackupExport {
    pub exported_at: String,
    pub version:     String,
    pub data:        serde_json::Value,
}

/// Response to POST /backup/import.
#[derive(Debug, Serialize, Deserialize)]
pub struct BackupImportResponse {
    pub imported_entities: usize,
    pub restored_at:       String,
}

/// Generic error body.
#[derive(Debug, Serialize, Deserialize)]
pub struct ApiError {
    pub error:   String,
    pub message: String,
    pub field:   Option<String>,
}
