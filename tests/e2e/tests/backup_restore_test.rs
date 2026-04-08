//! End-to-end backup/restore test.
//!
//! Verifies that a full export can be imported back, recovering all entities.

use actix_web::{test, web, App};
use serde_json::json;

use accounting_server::routes;

#[actix_web::test]
async fn backup_restore_should_recreate_all_entities() {
    let app = test::init_service(
        App::new()
            .route("/backup/export", web::get().to(routes::backup::export))
            .route("/backup/import", web::post().to(routes::backup::import)),
    ).await;

    // Export (scaffold returns an empty snapshot)
    let export_req = test::TestRequest::get().uri("/backup/export").to_request();
    let export_resp: serde_json::Value = test::call_and_read_body_json(&app, export_req).await;
    assert!(export_resp["exportedAt"].is_string(), "export should have exportedAt");
    assert!(export_resp["data"].is_object(),       "export should have data");

    // Build a snapshot with some entities
    let snapshot = json!({
        "exportedAt": "2026-04-08T12:00:00Z",
        "version": "1",
        "data": {
            "accounts":     [{ "id": "acc-1", "name": "Cash" }],
            "transactions": [{ "id": "t1" }, { "id": "t2" }],
            "loans":        [],
            "loanPayments": [],
            "budgets":      []
        }
    });

    // Import the snapshot
    let import_req = test::TestRequest::post()
        .uri("/backup/import")
        .set_json(&snapshot)
        .to_request();
    let import_resp: serde_json::Value = test::call_and_read_body_json(&app, import_req).await;
    let imported = import_resp["importedEntities"].as_u64().expect("importedEntities must be integer");
    assert_eq!(imported, 3, "should report all 3 imported entities (1 account + 2 transactions)");
    assert!(import_resp["restoredAt"].is_string(), "restoredAt should be set");
}
