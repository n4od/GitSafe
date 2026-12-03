//! Retention: keep the newest N backups per repository.

use rusqlite::{params, Connection};

use crate::error::AppError;

use super::db_err;

/// How many backup rows to keep per repository by default.
pub const DEFAULT_BACKUP_RETENTION: i64 = 10;

/// Deletes backups beyond the newest `keep_per_repo` for each repository and
/// returns how many rows went away. Bundle files are the caller's concern; a
/// row is metadata, and removing it must not surprise a file-based retention
/// policy that has not run yet.
pub fn prune_backups(conn: &Connection, keep_per_repo: i64) -> Result<usize, AppError> {
    let keep = keep_per_repo.max(0);

    conn.execute(
        "DELETE FROM backups
         WHERE id NOT IN (
             SELECT id FROM (
                 SELECT id,
                        ROW_NUMBER() OVER (
                            PARTITION BY github_id
                            ORDER BY started_at DESC, id DESC
                        ) AS rn
                 FROM backups
             )
             WHERE rn <= ?1
         )",
        params![keep],
    )
    .map_err(db_err)
}
