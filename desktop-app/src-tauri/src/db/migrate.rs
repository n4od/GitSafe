//! Hand-rolled, append-only migrations.
//!
//! Each migration is a `.sql` file embedded with `include_str!`, run inside a
//! transaction, and recorded in a `schema_migrations` ledger. Opening the
//! database runs migrations every time; already-applied versions are skipped.

use std::collections::HashSet;

use chrono::Utc;
use rusqlite::{params, Connection};

use crate::error::AppError;

use super::db_err;

/// Every schema version, in order. Append only: add `(N, include_str!(...))`,
/// never change an existing entry.
pub const MIGRATIONS: &[(i64, &str)] = &[(1, include_str!("../../migrations/0001_init.sql"))];

/// Applies any migrations the database has not seen yet.
pub fn migrate(conn: &mut Connection) -> Result<(), AppError> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS schema_migrations (
             version    INTEGER PRIMARY KEY,
             applied_at TEXT NOT NULL
         );",
    )
    .map_err(db_err)?;

    let applied = applied_versions(conn)?;

    for &(version, sql) in MIGRATIONS {
        if applied.contains(&version) {
            continue;
        }

        let tx = conn.transaction().map_err(db_err)?;
        tx.execute_batch(sql).map_err(db_err)?;
        tx.execute(
            "INSERT INTO schema_migrations (version, applied_at) VALUES (?1, ?2)",
            params![version, Utc::now().to_rfc3339()],
        )
        .map_err(db_err)?;
        tx.commit().map_err(db_err)?;

        tracing::info!(version, "applied database migration");
    }

    Ok(())
}

fn applied_versions(conn: &Connection) -> Result<HashSet<i64>, AppError> {
    let mut stmt = conn
        .prepare("SELECT version FROM schema_migrations")
        .map_err(db_err)?;
    let rows = stmt
        .query_map([], |row| row.get::<_, i64>(0))
        .map_err(db_err)?;

    let mut applied = HashSet::new();
    for row in rows {
        applied.insert(row.map_err(db_err)?);
    }
    Ok(applied)
}
