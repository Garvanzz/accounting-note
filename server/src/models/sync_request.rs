use serde::{Deserialize, Serialize};

/// A single entity change carried in a push payload.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncRecord {
    pub entity_type: String,
    pub entity_id:   String,
    pub version:     u64,
    pub operation:   String, // "create" | "update" | "delete"
    pub device_id:   String,
    pub updated_at:  String,
    pub payload:     Option<serde_json::Value>,
}

/// Body sent by a client on POST /sync/push.
#[derive(Debug, Serialize, Deserialize)]
pub struct PushRequest {
    pub device_id: String,
    pub records:   Vec<SyncRecord>,
}

/// Query params for GET /sync/pull.
#[derive(Debug, Serialize, Deserialize)]
pub struct PullQuery {
    /// Opaque cursor from a previous push/pull response.
    pub since: Option<String>,
    /// Maximum number of records to return (default 200, max 1000).
    pub limit: Option<usize>,
}
