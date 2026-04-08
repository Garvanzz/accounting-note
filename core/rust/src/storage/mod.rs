//! Storage module: SQLite schema and repository access.

pub mod repository;

use rusqlite::{Connection, Result};

const SCHEMA_SQL: &str = include_str!("schema.sql");

/// Open an in-memory or file-based SQLite database and apply the schema.
pub fn open(path: &str) -> Result<Connection> {
    let conn = if path == ":memory:" {
        Connection::open_in_memory()?
    } else {
        Connection::open(path)?
    };
    apply_schema(&conn)?;
    Ok(conn)
}

/// Run the embedded DDL to create tables and indexes (idempotent).
pub fn apply_schema(conn: &Connection) -> Result<()> {
    conn.execute_batch(SCHEMA_SQL)
}
