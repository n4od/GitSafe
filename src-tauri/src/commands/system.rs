//! System information and shell integration.

use std::path::Path;

use serde::Serialize;
use tauri_plugin_opener::OpenerExt;
use ts_rs::TS;

use crate::error::AppError;

/// Build and platform metadata shown in the status bar.
#[derive(Debug, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
pub struct SystemInfo {
    pub app_version: String,
    pub os: String,
    pub arch: String,
}

/// Returns build and platform metadata.
#[tauri::command]
#[must_use]
pub fn system_info() -> SystemInfo {
    SystemInfo {
        app_version: env!("CARGO_PKG_VERSION").to_string(),
        os: std::env::consts::OS.to_string(),
        arch: std::env::consts::ARCH.to_string(),
    }
}

/// Reveals a file (a bundle) in the OS file manager.
#[tauri::command]
pub fn system_reveal(app: tauri::AppHandle, path: String) -> Result<(), AppError> {
    app.opener()
        .reveal_item_in_dir(Path::new(&path))
        .map_err(|error| AppError::Internal(format!("could not reveal {path}: {error}")))
}
