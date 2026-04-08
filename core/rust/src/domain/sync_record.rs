use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Operation {
    Create,
    Update,
    Delete,
}

/// A sync envelope wrapping a single entity change.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SyncRecord {
    pub entity_type: String,
    pub entity_id: String,
    pub version: u64,
    pub operation: Operation,
    pub device_id: String,
    pub updated_at: String,
    pub payload: Option<serde_json::Value>,
}

impl SyncRecord {
    pub fn new_create(
        entity_type: impl Into<String>,
        entity_id: impl Into<String>,
        version: u64,
        device_id: impl Into<String>,
        updated_at: impl Into<String>,
        payload: serde_json::Value,
    ) -> Self {
        Self {
            entity_type: entity_type.into(),
            entity_id: entity_id.into(),
            version,
            operation: Operation::Create,
            device_id: device_id.into(),
            updated_at: updated_at.into(),
            payload: Some(payload),
        }
    }
}
