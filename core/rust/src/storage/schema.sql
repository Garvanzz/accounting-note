CREATE TABLE IF NOT EXISTS accounts (
    id              TEXT PRIMARY KEY,
    name            TEXT NOT NULL,
    currency        TEXT NOT NULL,
    initial_balance INTEGER NOT NULL DEFAULT 0,
    note            TEXT,
    created_at      TEXT NOT NULL,
    deleted_at      TEXT
);

CREATE TABLE IF NOT EXISTS transactions (
    id              TEXT PRIMARY KEY,
    account_id      TEXT NOT NULL REFERENCES accounts(id),
    to_account_id   TEXT REFERENCES accounts(id),
    amount          INTEGER NOT NULL,   -- positive=income, negative=expense
    currency        TEXT NOT NULL,
    category_id     TEXT,
    note            TEXT,
    transacted_at   TEXT NOT NULL,
    created_at      TEXT NOT NULL,
    deleted_at      TEXT
);

CREATE INDEX IF NOT EXISTS idx_transactions_account ON transactions(account_id);
CREATE INDEX IF NOT EXISTS idx_transactions_transacted ON transactions(transacted_at);
CREATE INDEX IF NOT EXISTS idx_transactions_category ON transactions(category_id);

CREATE TABLE IF NOT EXISTS loans (
    id              TEXT PRIMARY KEY,
    account_id      TEXT NOT NULL REFERENCES accounts(id),
    name            TEXT NOT NULL,
    principal       INTEGER NOT NULL,
    currency        TEXT NOT NULL,
    annual_rate_bps INTEGER NOT NULL DEFAULT 0,
    start_date      TEXT NOT NULL,
    term_months     INTEGER NOT NULL,
    created_at      TEXT NOT NULL,
    paid_off_at     TEXT
);

CREATE TABLE IF NOT EXISTS loan_payments (
    id                TEXT PRIMARY KEY,
    loan_id           TEXT NOT NULL REFERENCES loans(id),
    amount            INTEGER NOT NULL,
    principal_portion INTEGER NOT NULL,
    interest_portion  INTEGER NOT NULL,
    paid_at           TEXT NOT NULL,
    created_at        TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_loan_payments_loan ON loan_payments(loan_id);

CREATE TABLE IF NOT EXISTS budgets (
    id           TEXT PRIMARY KEY,
    name         TEXT NOT NULL,
    category_id  TEXT,
    limit_amount INTEGER NOT NULL,
    currency     TEXT NOT NULL,
    period_type  TEXT NOT NULL,  -- 'monthly'|'weekly'|'yearly'|'custom'
    period_start TEXT,
    period_end   TEXT,
    created_at   TEXT NOT NULL,
    deleted_at   TEXT
);

CREATE TABLE IF NOT EXISTS sync_records (
    id           INTEGER PRIMARY KEY AUTOINCREMENT,
    entity_type  TEXT NOT NULL,
    entity_id    TEXT NOT NULL,
    version      INTEGER NOT NULL,
    operation    TEXT NOT NULL,  -- 'create'|'update'|'delete'
    device_id    TEXT NOT NULL,
    updated_at   TEXT NOT NULL,
    payload      TEXT,           -- JSON blob, NULL for deletes
    synced_at    TEXT            -- NULL = not yet pushed to server
);

CREATE INDEX IF NOT EXISTS idx_sync_unsynced ON sync_records(synced_at) WHERE synced_at IS NULL;
CREATE INDEX IF NOT EXISTS idx_sync_entity   ON sync_records(entity_type, entity_id);
