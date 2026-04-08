use actix_web::{test, web, App};
use serde_json::json;

// Re-use routes directly (no extern crate needed since tests live in the same workspace)
use accounting_server::routes;

#[actix_web::test]
async fn sync_push_should_return_applied_changes_and_conflicts() {
    let app = test::init_service(
        App::new()
            .route("/sync/push", web::post().to(routes::sync::push))
    ).await;

    let payload = json!({
        "deviceId": "device-a",
        "records": [
            {
                "entityType": "Transaction",
                "entityId":   "txn-1",
                "version":    1,
                "operation":  "create",
                "deviceId":   "device-a",
                "updatedAt":  "2026-04-08T10:00:00Z",
                "payload":    { "amount": -500 }
            }
        ]
    });

    let req = test::TestRequest::post()
        .uri("/sync/push")
        .set_json(&payload)
        .to_request();

    let resp: serde_json::Value = test::call_and_read_body_json(&app, req).await;
    assert!(resp["appliedChanges"].as_array().unwrap().contains(&json!("txn-1")));
    assert!(resp["conflicts"].as_array().unwrap().is_empty());
    assert!(resp["nextCursor"].as_str().is_some());
}

#[actix_web::test]
async fn sync_pull_should_return_records_and_cursor() {
    let app = test::init_service(
        App::new()
            .route("/sync/pull", web::get().to(routes::sync::pull))
    ).await;

    let req = test::TestRequest::get()
        .uri("/sync/pull?since=cursor:2026-01-01")
        .to_request();

    let resp: serde_json::Value = test::call_and_read_body_json(&app, req).await;
    assert!(resp["records"].as_array().is_some());
    assert!(resp["nextCursor"].as_str().is_some());
}

#[actix_web::test]
async fn backup_export_should_return_full_snapshot() {
    let app = test::init_service(
        App::new()
            .route("/backup/export", web::get().to(routes::backup::export))
    ).await;

    let req = test::TestRequest::get().uri("/backup/export").to_request();
    let resp: serde_json::Value = test::call_and_read_body_json(&app, req).await;
    assert!(resp["exportedAt"].as_str().is_some());
    assert!(resp["data"].is_object());
}

#[actix_web::test]
async fn backup_import_should_report_imported_count() {
    let app = test::init_service(
        App::new()
            .route("/backup/import", web::post().to(routes::backup::import))
    ).await;

    let snapshot = json!({
        "accounts":     [{"id": "acc-1"}],
        "transactions": [{"id": "t1"}, {"id": "t2"}]
    });

    let req = test::TestRequest::post()
        .uri("/backup/import")
        .set_json(&snapshot)
        .to_request();

    let resp: serde_json::Value = test::call_and_read_body_json(&app, req).await;
    assert_eq!(resp["importedEntities"].as_u64().unwrap(), 3);
}
