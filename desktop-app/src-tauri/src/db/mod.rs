//! `SQLite` persistence.
//!
//! One database file, one connection behind a mutex, WAL for readers. Queries
//! are short and indexed; a connection pool would add a checkout and a
//! semaphore to save microseconds. Blocking work runs on `spawn_blocking` via
//! [`Db::with_connection`] so a slow query cannot stall the async runtime.

pub mod backups;
pub mod migrate;
pub mod models;
pub mod repos;
pub mod retention;
pub mod settings;

#[cfg(test)]
mod tests;

use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard};

use rusqlite::Connection;

use crate::error::AppError;

/// A handle to the database. Cheap to clone (`Arc` inside).
#[derive(Clone)]
pub struct Db {
    inner: Arc<Mutex<Connection>>,
}

impl Db {
    /// Opens (or creates) the database, applies pragmas, and runs migrations.
    pub fn open(path: impl AsRef<Path>) -> Result<Self, AppError> {
        let mut conn = Connection::open(path).map_err(db_err)?;
        conn.execute_batch(
            "PRAGMA journal_mode = WAL;
             PRAGMA foreign_keys = ON;
             PRAGMA busy_timeout = 5000;",
        )
        .map_err(db_err)?;
        migrate::migrate(&mut conn)?;
        Ok(Self {
            inner: Arc::new(Mutex::new(conn)),
        })
    }

    /// An in-memory database with migrations applied. Tests only.
    #[cfg(test)]
    pub fn open_in_memory() -> Result<Self, AppError> {
        let mut conn = Connection::open_in_memory().map_err(db_err)?;
        conn.execute_batch("PRAGMA foreign_keys = ON;")
            .map_err(db_err)?;
        migrate::migrate(&mut conn)?;
        Ok(Self {
            inner: Arc::new(Mutex::new(conn)),
        })
    }

    /// Borrows the connection synchronously. Tests and short internal work use
    /// this; request paths go through [`Db::with_connection`].
    pub fn connection(&self) -> Result<MutexGuard<'_, Connection>, AppError> {
        self.inner.lock().map_err(|_| poisoned())
    }

    /// Runs a query on the blocking pool.
    pub async fn with_connection<T, F>(&self, f: F) -> Result<T, AppError>
    where
        F: FnOnce(&Connection) -> Result<T, AppError> + Send + 'static,
        T: Send + 'static,
    {
        let inner = Arc::clone(&self.inner);
        tauri::async_runtime::spawn_blocking(move || {
            let conn = inner.lock().map_err(|_| poisoned())?;
            f(&conn)
        })
        .await
        .map_err(|error| AppError::Internal(format!("database task failed: {error}")))?
    }
}

fn poisoned() -> AppError {
    AppError::Internal("the database mutex was poisoned by an earlier panic".to_owned())
}

/// Maps a `rusqlite` failure onto the wire error contract.
pub(crate) fn db_err(error: rusqlite::Error) -> AppError {
    AppError::db(error)
}
