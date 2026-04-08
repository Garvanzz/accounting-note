use actix_web::{web, HttpResponse};
use chrono::Utc;

use crate::models::{
    conflict::ResolveRequest,
    sync_request::{PushRequest, PullQuery},
    sync_response::{PullResponse, PushResponse},
};

/// POST /sync/push
///
/// Client uploads local changes.  For each record the server:
///   - Accepts it (no conflict) → added to applied_changes
///   - Detects conflict (server version > client version) → added to conflicts
pub async fn push(body: web::Json<PushRequest>) -> HttpResponse {
    let now = Utc::now().to_rfc3339();
    let mut applied = Vec::new();
    let conflicts  = Vec::new(); // conflict detection is a server-state concern;
                                  // placeholder: always accept for scaffold

    for record in &body.records {
        // TODO (persistence): store into server SQLite / DB
        applied.push(record.entity_id.clone());
    }

    HttpResponse::Ok().json(PushResponse {
        applied_changes:   applied,
        conflicts,
        server_checkpoint: now.clone(),
        next_cursor:       format!("cursor:{now}"),
    })
}

/// GET /sync/pull?since=<cursor>&limit=<n>
///
/// Server returns records newer than the client's cursor.
pub async fn pull(query: web::Query<PullQuery>) -> HttpResponse {
    let now = Utc::now().to_rfc3339();
    // TODO (persistence): fetch records from server DB newer than query.since
    let _ = &query.since;

    HttpResponse::Ok().json(PullResponse {
        records:     vec![],
        next_cursor: format!("cursor:{now}"),
        has_more:    false,
    })
}

/// POST /sync/resolve
///
/// Client submits conflict resolution decisions.
pub async fn resolve(body: web::Json<ResolveRequest>) -> HttpResponse {
    let resolved = body.resolutions.len();
    // TODO (persistence): apply resolutions to server DB
    HttpResponse::Ok().json(serde_json::json!({ "resolvedCount": resolved }))
}
