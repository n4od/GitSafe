//! Backup rows.

use std::collections::HashMap;

use rusqlite::{params, Connection, OptionalExtension};

use crate::error::AppError;

use super::db_err;
use super::models::{Backup, BackupOutcome, NewBackup};

const COLUMNS: &str = "id, github_id, destination, status, started_at, finished_at, \
                       bundle_name, bundle_path, drive_file_id, size_bytes, sha256, \
                       commit_count, error";

/// Opens a backup row and returns its id.
pub fn start(conn: &Connection, backup: &NewBackup) -> Result<i64, AppError> {
    conn.execute(
        "INSERT INTO backups (github_id, destination, status, started_at, bundle_name)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![
            backup.github_id,
            backup.destination.as_str(),
            backup.status.as_str(),
            backup.started_at.as_str(),
            backup.bundle_name.as_deref(),
        ],
    )
    .map_err(db_err)?;

    Ok(conn.last_insert_rowid())
}

/// Closes a backup row with its outcome.
pub fn finish(conn: &Connection, id: i64, outcome: &BackupOutcome) -> Result<(), AppError> {
    conn.execute(
        "UPDATE backups
         SET status = ?1, finished_at = ?2, bundle_path = ?3, size_bytes = ?4,
             sha256 = ?5, commit_count = ?6, error = ?7
         WHERE id = ?8",
        params![
            outcome.status.as_str(),
            outcome.finished_at.as_str(),
            outcome.bundle_path.as_deref(),
            outcome.size_bytes,
            outcome.sha256.as_deref(),
            outcome.commit_count,
            outcome.error.as_deref(),
            id,
        ],
    )
    .map_err(db_err)?;
    Ok(())
}

pub fn list_for_repo(conn: &Connection, github_id: i64) -> Result<Vec<Backup>, AppError> {
    let sql = format!(
        "SELECT {COLUMNS} FROM backups WHERE github_id = ?1 \
         ORDER BY started_at DESC, id DESC"
    );
    let mut stmt = conn.prepare(&sql).map_err(db_err)?;
    let rows = stmt
        .query_map(params![github_id], row_to_backup)
        .map_err(db_err)?;

    let mut backups = Vec::new();
    for row in rows {
        backups.push(row.map_err(db_err)?);
    }
    Ok(backups)
}

pub fn latest_for_repo(conn: &Connection, github_id: i64) -> Result<Option<Backup>, AppError> {
    let sql = format!(
        "SELECT {COLUMNS} FROM backups WHERE github_id = ?1 \
         ORDER BY started_at DESC, id DESC LIMIT 1"
    );
    conn.query_row(&sql, params![github_id], row_to_backup)
        .optional()
        .map_err(db_err)
}

/// The newest backup per repository, keyed by `github_id`.
pub fn latest_by_repo(conn: &Connection) -> Result<HashMap<i64, Backup>, AppError> {
    let sql = format!(
        "SELECT {COLUMNS} FROM (
             SELECT *,
                    ROW_NUMBER() OVER (
                        PARTITION BY github_id
                        ORDER BY started_at DESC, id DESC
                    ) AS rn
             FROM backups
         ) WHERE rn = 1"
    );
    let mut stmt = conn.prepare(&sql).map_err(db_err)?;
    let rows = stmt.query_map([], row_to_backup).map_err(db_err)?;

    let mut latest = HashMap::new();
    for row in rows {
        let backup = row.map_err(db_err)?;
        latest.insert(backup.github_id, backup);
    }
    Ok(latest)
}

fn row_to_backup(row: &rusqlite::Row<'_>) -> rusqlite::Result<Backup> {
    Ok(Backup {
        id: row.get(0)?,
        github_id: row.get(1)?,
        destination: row.get(2)?,
        status: row.get(3)?,
        started_at: row.get(4)?,
        finished_at: row.get(5)?,
        bundle_name: row.get(6)?,
        bundle_path: row.get(7)?,
        drive_file_id: row.get(8)?,
        size_bytes: row.get(9)?,
        sha256: row.get(10)?,
        commit_count: row.get(11)?,
        error: row.get(12)?,
    })
}
