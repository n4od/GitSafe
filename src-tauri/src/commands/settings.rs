//! User settings commands.

use tauri::{AppHandle, State};

use crate::db::{self, Db};
use crate::error::AppError;

const DESTINATION_KEY: &str = "destination";

/// The backup destination. Falls back to `Downloads/GitSafe` when unset.
#[tauri::command]
pub fn settings_destination(app: AppHandle, database: State<'_, Db>) -> Result<String, AppError> {
    let conn = database.connection()?;
    if let Some(value) = db::settings::get(&conn, DESTINATION_KEY)? {
        let trimmed = value.trim().to_owned();
        if !trimmed.is_empty() {
            return Ok(trimmed);
        }
    }

    let destination = crate::paths::default_destination(&app)?;
    Ok(destination.to_string_lossy().into_owned())
}

/// Stores a new backup destination. The directory is created on first backup.
#[tauri::command]
pub fn settings_set_destination(database: State<'_, Db>, path: String) -> Result<(), AppError> {
    let conn = database.connection()?;
    db::settings::set(&conn, DESTINATION_KEY, path.trim())
}
