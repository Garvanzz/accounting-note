use accounting_core::storage;
use accounting_core::storage::repository as repo;
use accounting_core::domain::{Account, Transaction};

fn open_test_db() -> rusqlite::Connection {
    storage::open(":memory:").expect("in-memory db should open")
}

// ─── Schema tests ──────────────────────────────────────────────────────────

#[test]
fn schema_should_create_accounts_transactions_loans_budgets_tables() {
    let conn = open_test_db();
    // Verify each table exists by querying sqlite_master
    let tables: Vec<String> = {
        let mut stmt = conn.prepare(
            "SELECT name FROM sqlite_master WHERE type='table' ORDER BY name"
        ).unwrap();
        stmt.query_map([], |row| row.get(0))
            .unwrap()
            .map(|r| r.unwrap())
            .collect()
    };
    assert!(tables.contains(&"accounts".to_string()),      "accounts table missing");
    assert!(tables.contains(&"transactions".to_string()),  "transactions table missing");
    assert!(tables.contains(&"loans".to_string()),         "loans table missing");
    assert!(tables.contains(&"loan_payments".to_string()), "loan_payments table missing");
    assert!(tables.contains(&"budgets".to_string()),       "budgets table missing");
    assert!(tables.contains(&"sync_records".to_string()),  "sync_records table missing");
}

// ─── Account CRUD ──────────────────────────────────────────────────────────

#[test]
fn repository_should_persist_and_load_account() {
    let conn = open_test_db();
    let acc = Account {
        id: "acc-1".into(),
        name: "Cash".into(),
        currency: "CNY".into(),
        initial_balance: 10_000,
        note: None,
        created_at: "2026-01-01T00:00:00Z".into(),
        deleted_at: None,
    };
    repo::insert_account(&conn, &acc).unwrap();
    let loaded = repo::get_account(&conn, "acc-1").unwrap().expect("should find account");
    assert_eq!(loaded.name, "Cash");
    assert_eq!(loaded.initial_balance, 10_000);
}

#[test]
fn list_accounts_excludes_deleted() {
    let conn = open_test_db();
    let mut acc = Account {
        id: "acc-1".into(), name: "Cash".into(), currency: "CNY".into(),
        initial_balance: 0, note: None, created_at: "2026-01-01T00:00:00Z".into(),
        deleted_at: Some("2026-02-01T00:00:00Z".into()),
    };
    repo::insert_account(&conn, &acc).unwrap();
    acc.id = "acc-2".into();
    acc.deleted_at = None;
    repo::insert_account(&conn, &acc).unwrap();
    let active = repo::list_accounts(&conn).unwrap();
    assert_eq!(active.len(), 1);
    assert_eq!(active[0].id, "acc-2");
}

// ─── Transaction CRUD ─────────────────────────────────────────────────────

#[test]
fn repository_should_persist_and_load_transaction() {
    let conn = open_test_db();
    // Must insert account first (FK)
    let acc = Account {
        id: "acc-1".into(), name: "Cash".into(), currency: "CNY".into(),
        initial_balance: 0, note: None, created_at: "2026-01-01T00:00:00Z".into(),
        deleted_at: None,
    };
    repo::insert_account(&conn, &acc).unwrap();

    let txn = Transaction {
        id: "txn-1".into(),
        account_id: "acc-1".into(),
        to_account_id: None,
        amount: -500,
        currency: "CNY".into(),
        category_id: None,
        note: Some("Coffee".into()),
        transacted_at: "2026-04-08T09:00:00Z".into(),
        created_at: "2026-04-08T09:00:00Z".into(),
        deleted_at: None,
    };
    repo::insert_transaction(&conn, &txn).unwrap();

    let loaded = repo::get_transaction(&conn, "txn-1").unwrap().expect("should find txn");
    assert_eq!(loaded.amount, -500);
    assert_eq!(loaded.note.as_deref(), Some("Coffee"));
}

// ─── Sync records ─────────────────────────────────────────────────────────

#[test]
fn unsynced_records_are_returned_after_insert() {
    let conn = open_test_db();
    repo::insert_sync_record(
        &conn, "Transaction", "txn-1", 1, "create",
        "device-a", "2026-04-08T10:00:00Z", Some(r#"{"amount":-500}"#),
    ).unwrap();
    let unsynced = repo::list_unsynced(&conn).unwrap();
    assert_eq!(unsynced.len(), 1);
}

#[test]
fn mark_synced_removes_record_from_unsynced_list() {
    let conn = open_test_db();
    let row_id = repo::insert_sync_record(
        &conn, "Transaction", "txn-1", 1, "create",
        "device-a", "2026-04-08T10:00:00Z", None,
    ).unwrap();
    repo::mark_synced(&conn, row_id, "2026-04-08T10:01:00Z").unwrap();
    let unsynced = repo::list_unsynced(&conn).unwrap();
    assert!(unsynced.is_empty(), "no unsynced records after mark_synced");
}
