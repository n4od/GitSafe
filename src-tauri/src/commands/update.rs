//! In-app update commands.

use tauri::AppHandle;

use crate::error::AppError;
use crate::update::{self, UpdateInfo};

/// The version this build reports.
///
/// Read from the packaged app, not `CARGO_PKG_VERSION`, so the number Settings
/// shows is the one the updater compares against.
#[tauri::command]
#[must_use]
pub fn app_version(app: AppHandle) -> String {
    app.package_info().version.to_string()
}

/// Asks whether a newer release exists.
#[tauri::command]
pub async fn update_check(app: AppHandle) -> Result<Option<UpdateInfo>, AppError> {
    update::check(&app).await
}

/// The last check's answer, so the UI can catch up after subscribing.
#[tauri::command]
#[must_use]
pub fn update_pending(app: AppHandle) -> Option<UpdateInfo> {
    update::pending(&app)
}

/// Downloads and installs the newer release, then restarts.
#[tauri::command]
pub async fn update_install(app: AppHandle) -> Result<(), AppError> {
    update::install(&app).await
}
