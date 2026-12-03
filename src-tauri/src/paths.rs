//! Well-known directories.

use std::path::PathBuf;

use tauri::{AppHandle, Manager};

use crate::error::AppError;

/// The folder `GitSafe` uses when the user has not chosen one: `GitSafe` inside
/// the OS Downloads directory. Falls back to `<app data>/backups` only when the
/// Downloads directory cannot be resolved.
pub fn default_destination(app: &AppHandle) -> Result<PathBuf, AppError> {
    if let Ok(downloads) = app.path().download_dir() {
        return Ok(downloads.join("GitSafe"));
    }

    let base = app
        .path()
        .app_data_dir()
        .map_err(|error| AppError::Config(format!("cannot resolve the data directory: {error}")))?;
    Ok(base.join("backups"))
}
