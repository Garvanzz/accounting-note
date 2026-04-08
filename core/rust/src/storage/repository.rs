use rusqlite::{Connection, params, Result};

use crate::domain::{Account, Budget, BudgetPeriod, Loan, LoanPayment, Transaction};

// ─────────────────────────── Accounts ────────────────────────────────────────

pub fn insert_account(conn: &Connection, a: &Account) -> Result<()> {
    conn.execute(
        "INSERT INTO accounts (id, name, currency, initial_balance, note, created_at, deleted_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![a.id, a.name, a.currency, a.initial_balance, a.note, a.created_at, a.deleted_at],
    )?;
    Ok(())
}

pub fn get_account(conn: &Connection, id: &str) -> Result<Option<Account>> {
    let mut stmt = conn.prepare(
        "SELECT id, name, currency, initial_balance, note, created_at, deleted_at
         FROM accounts WHERE id = ?1",
    )?;
    let mut rows = stmt.query(params![id])?;
    Ok(rows.next()?.map(|row| Account {
        id:              row.get(0).unwrap(),
        name:            row.get(1).unwrap(),
        currency:        row.get(2).unwrap(),
        initial_balance: row.get(3).unwrap(),
        note:            row.get(4).unwrap(),
        created_at:      row.get(5).unwrap(),
        deleted_at:      row.get(6).unwrap(),
    }))
}

pub fn list_accounts(conn: &Connection) -> Result<Vec<Account>> {
    let mut stmt = conn.prepare(
        "SELECT id, name, currency, initial_balance, note, created_at, deleted_at
         FROM accounts WHERE deleted_at IS NULL ORDER BY created_at",
    )?;
    let rows = stmt.query_map([], |row| {
        Ok(Account {
            id:              row.get(0)?,
            name:            row.get(1)?,
            currency:        row.get(2)?,
            initial_balance: row.get(3)?,
            note:            row.get(4)?,
            created_at:      row.get(5)?,
            deleted_at:      row.get(6)?,
        })
    })?;
    rows.collect()
}

// ─────────────────────────── Transactions ────────────────────────────────────

pub fn insert_transaction(conn: &Connection, t: &Transaction) -> Result<()> {
    conn.execute(
        "INSERT INTO transactions
         (id, account_id, to_account_id, amount, currency, category_id, note, transacted_at, created_at, deleted_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
        params![
            t.id, t.account_id, t.to_account_id, t.amount, t.currency,
            t.category_id, t.note, t.transacted_at, t.created_at, t.deleted_at
        ],
    )?;
    Ok(())
}

pub fn get_transaction(conn: &Connection, id: &str) -> Result<Option<Transaction>> {
    let mut stmt = conn.prepare(
        "SELECT id, account_id, to_account_id, amount, currency, category_id, note,
                transacted_at, created_at, deleted_at
         FROM transactions WHERE id = ?1",
    )?;
    let mut rows = stmt.query(params![id])?;
    Ok(rows.next()?.map(|row| Transaction {
        id:             row.get(0).unwrap(),
        account_id:     row.get(1).unwrap(),
        to_account_id:  row.get(2).unwrap(),
        amount:         row.get(3).unwrap(),
        currency:       row.get(4).unwrap(),
        category_id:    row.get(5).unwrap(),
        note:           row.get(6).unwrap(),
        transacted_at:  row.get(7).unwrap(),
        created_at:     row.get(8).unwrap(),
        deleted_at:     row.get(9).unwrap(),
    }))
}

pub fn list_transactions_for_account(conn: &Connection, account_id: &str) -> Result<Vec<Transaction>> {
    let mut stmt = conn.prepare(
        "SELECT id, account_id, to_account_id, amount, currency, category_id, note,
                transacted_at, created_at, deleted_at
         FROM transactions
         WHERE account_id = ?1 AND deleted_at IS NULL
         ORDER BY transacted_at DESC",
    )?;
    let rows = stmt.query_map(params![account_id], |row| {
        Ok(Transaction {
            id:             row.get(0)?,
            account_id:     row.get(1)?,
            to_account_id:  row.get(2)?,
            amount:         row.get(3)?,
            currency:       row.get(4)?,
            category_id:    row.get(5)?,
            note:           row.get(6)?,
            transacted_at:  row.get(7)?,
            created_at:     row.get(8)?,
            deleted_at:     row.get(9)?,
        })
    })?;
    rows.collect()
}

// ─────────────────────────── Loans ───────────────────────────────────────────

pub fn insert_loan(conn: &Connection, l: &Loan) -> Result<()> {
    conn.execute(
        "INSERT INTO loans
         (id, account_id, name, principal, currency, annual_rate_bps, start_date, term_months, created_at, paid_off_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
        params![
            l.id, l.account_id, l.name, l.principal, l.currency,
            l.annual_rate_bps, l.start_date, l.term_months, l.created_at, l.paid_off_at
        ],
    )?;
    Ok(())
}

pub fn insert_loan_payment(conn: &Connection, p: &LoanPayment) -> Result<()> {
    conn.execute(
        "INSERT INTO loan_payments
         (id, loan_id, amount, principal_portion, interest_portion, paid_at, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![
            p.id, p.loan_id, p.amount, p.principal_portion,
            p.interest_portion, p.paid_at, p.created_at
        ],
    )?;
    Ok(())
}

pub fn get_loan_payments(conn: &Connection, loan_id: &str) -> Result<Vec<LoanPayment>> {
    let mut stmt = conn.prepare(
        "SELECT id, loan_id, amount, principal_portion, interest_portion, paid_at, created_at
         FROM loan_payments WHERE loan_id = ?1 ORDER BY paid_at",
    )?;
    let rows = stmt.query_map(params![loan_id], |row| {
        Ok(LoanPayment {
            id:               row.get(0)?,
            loan_id:          row.get(1)?,
            amount:           row.get(2)?,
            principal_portion:row.get(3)?,
            interest_portion: row.get(4)?,
            paid_at:          row.get(5)?,
            created_at:       row.get(6)?,
        })
    })?;
    rows.collect()
}

// ─────────────────────────── Budgets ─────────────────────────────────────────

pub fn insert_budget(conn: &Connection, b: &Budget) -> Result<()> {
    let (period_type, period_start, period_end) = match &b.period {
        BudgetPeriod::Monthly => ("monthly", None, None),
        BudgetPeriod::Weekly  => ("weekly",  None, None),
        BudgetPeriod::Yearly  => ("yearly",  None, None),
        BudgetPeriod::Custom { start, end } => ("custom", Some(start.as_str()), Some(end.as_str())),
    };
    conn.execute(
        "INSERT INTO budgets
         (id, name, category_id, limit_amount, currency, period_type, period_start, period_end, created_at, deleted_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
        params![
            b.id, b.name, b.category_id, b.limit_amount, b.currency,
            period_type, period_start, period_end, b.created_at, b.deleted_at
        ],
    )?;
    Ok(())
}

// ─────────────────────────── Sync Records ────────────────────────────────────

/// Insert a sync record (produced when any entity is created/updated/deleted).
pub fn insert_sync_record(
    conn: &Connection,
    entity_type: &str,
    entity_id: &str,
    version: u64,
    operation: &str,
    device_id: &str,
    updated_at: &str,
    payload: Option<&str>,
) -> Result<i64> {
    conn.execute(
        "INSERT INTO sync_records
         (entity_type, entity_id, version, operation, device_id, updated_at, payload)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![entity_type, entity_id, version, operation, device_id, updated_at, payload],
    )?;
    Ok(conn.last_insert_rowid())
}

/// Return all sync records that have not yet been pushed to the server.
pub fn list_unsynced(conn: &Connection) -> Result<Vec<(i64, String, String, u64, String, String, String, Option<String>)>> {
    let mut stmt = conn.prepare(
        "SELECT id, entity_type, entity_id, version, operation, device_id, updated_at, payload
         FROM sync_records WHERE synced_at IS NULL ORDER BY id",
    )?;
    let rows = stmt.query_map([], |row| {
        Ok((
            row.get::<_, i64>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, String>(2)?,
            row.get::<_, u64>(3)?,
            row.get::<_, String>(4)?,
            row.get::<_, String>(5)?,
            row.get::<_, String>(6)?,
            row.get::<_, Option<String>>(7)?,
        ))
    })?;
    rows.collect()
}

/// Mark a sync record as pushed.
pub fn mark_synced(conn: &Connection, record_id: i64, synced_at: &str) -> Result<()> {
    conn.execute(
        "UPDATE sync_records SET synced_at = ?1 WHERE id = ?2",
        params![synced_at, record_id],
    )?;
    Ok(())
}
