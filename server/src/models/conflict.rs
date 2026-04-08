use serde::{Deserialize, Serialize};
use super::sync_request::SyncRecord;

/// Represents a conflict detected during a push.
/// Both the server's current version and the client's proposed version are
/// preserved; the client must choose or merge.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Conflict {
    pub entity_id:      String,
    pub server_version: u64,
    pub client_version: u64,
    pub server_record:  SyncRecord,
    pub client_record:  SyncRecord,
}

/// A resolution decision submitted by the client.
#[derive(Debug, Serialize, Deserialize)]
pub struct ConflictResolution {
    pub entity_id:      String,
    /// "server" | "client" | "merged"
    pub chosen_version: String,
    pub merged_payload: Option<serde_json::Value>,
}

/// Body of POST /sync/resolve.
#[derive(Debug, Serialize, Deserialize)]
pub struct ResolveRequest {
    pub device_id:   String,
    pub resolutions: Vec<ConflictResolution>,
}
