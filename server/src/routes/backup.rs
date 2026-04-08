use actix_web::{web, HttpResponse};
use chrono::Utc;

use crate::models::sync_response::{BackupExport, BackupImportResponse};

/// GET /backup/export
///
/// Returns a full snapshot of all entities as JSON.
pub async fn export() -> HttpResponse {
    // TODO (persistence): read all entities from server DB and serialise
    let now = Utc::now().to_rfc3339();
    HttpResponse::Ok().json(BackupExport {
        exported_at: now,
        version:     "1".into(),
        data:        serde_json::json!({
            "accounts":      [],
            "transactions":  [],
            "loans":         [],
            "loan_payments": [],
            "budgets":       []
        }),
    })
}

/// POST /backup/import
///
/// Replaces all server-side data with the provided snapshot.
/// **Destructive — use with caution.**
pub async fn import(body: web::Json<serde_json::Value>) -> HttpResponse {
    let now = Utc::now().to_rfc3339();
    // TODO (persistence): clear + re-import entities
    let imported = body
        .as_object()
        .map(|m| m.values().filter_map(|v| v.as_array()).map(|a| a.len()).sum())
        .unwrap_or(0usize);

    HttpResponse::Ok().json(BackupImportResponse {
        imported_entities: imported,
        restored_at:       now,
    })
}
