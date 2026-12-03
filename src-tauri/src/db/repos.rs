//! Repository rows.

use rusqlite::{params, Connection, OptionalExtension};

use crate::error::AppError;

use super::db_err;
use super::models::Repository;

const COLUMNS: &str = "github_id, owner, name, full_name, private, fork, archived, \
                       default_branch, clone_url, size_kb, pushed_at, updated_at, \
                       selected, last_error";

/// Inserts or refreshes a repository. A conflict preserves `selected`, which is
/// the user's choice rather than fresh API data.
pub fn upsert(conn: &Connection, repo: &Repository) -> Result<(), AppError> {
    let sql = format!(
        "INSERT INTO repositories ({COLUMNS})
         VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14)
         ON CONFLICT(github_id) DO UPDATE SET
             owner = excluded.owner,
             name = excluded.name,
             full_name = excluded.full_name,
             private = excluded.private,
             fork = excluded.fork,
             archived = excluded.archived,
             default_branch = excluded.default_branch,
             clone_url = excluded.clone_url,
             size_kb = excluded.size_kb,
             pushed_at = excluded.pushed_at,
             updated_at = excluded.updated_at,
             last_error = excluded.last_error"
    );

    conn.execute(
        &sql,
        params![
            repo.github_id,
            repo.owner.as_str(),
            repo.name.as_str(),
            repo.full_name.as_str(),
            repo.private,
            repo.fork,
            repo.archived,
            repo.default_branch.as_str(),
            repo.clone_url.as_str(),
            repo.size_kb,
            repo.pushed_at.as_deref(),
            repo.updated_at.as_deref(),
            repo.selected,
            repo.last_error.as_deref(),
        ],
    )
    .map_err(db_err)?;

    Ok(())
}

pub fn list(conn: &Connection) -> Result<Vec<Repository>, AppError> {
    let sql = format!("SELECT {COLUMNS} FROM repositories ORDER BY full_name COLLATE NOCASE");
    let mut stmt = conn.prepare(&sql).map_err(db_err)?;
    let rows = stmt.query_map([], row_to_repository).map_err(db_err)?;

    let mut repositories = Vec::new();
    for row in rows {
        repositories.push(row.map_err(db_err)?);
    }
    Ok(repositories)
}

pub fn get(conn: &Connection, github_id: i64) -> Result<Option<Repository>, AppError> {
    let sql = format!("SELECT {COLUMNS} FROM repositories WHERE github_id = ?1");
    conn.query_row(&sql, params![github_id], row_to_repository)
        .optional()
        .map_err(db_err)
}

pub fn set_selected(conn: &Connection, github_id: i64, selected: bool) -> Result<(), AppError> {
    conn.execute(
        "UPDATE repositories SET selected = ?1 WHERE github_id = ?2",
        params![selected, github_id],
    )
    .map_err(db_err)?;
    Ok(())
}

/// Deletes a repository. Its backups cascade away with it.
pub fn remove(conn: &Connection, github_id: i64) -> Result<(), AppError> {
    conn.execute(
        "DELETE FROM repositories WHERE github_id = ?1",
        params![github_id],
    )
    .map_err(db_err)?;
    Ok(())
}

fn row_to_repository(row: &rusqlite::Row<'_>) -> rusqlite::Result<Repository> {
    Ok(Repository {
        github_id: row.get(0)?,
        owner: row.get(1)?,
        name: row.get(2)?,
        full_name: row.get(3)?,
        private: row.get(4)?,
        fork: row.get(5)?,
        archived: row.get(6)?,
        default_branch: row.get::<_, Option<String>>(7)?.unwrap_or_default(),
        clone_url: row.get::<_, Option<String>>(8)?.unwrap_or_default(),
        size_kb: row.get::<_, Option<i64>>(9)?.unwrap_or_default(),
        pushed_at: row.get(10)?,
        updated_at: row.get(11)?,
        selected: row.get(12)?,
        last_error: row.get(13)?,
    })
}
