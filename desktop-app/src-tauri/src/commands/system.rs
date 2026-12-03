//! System information exposed to the shell.

use serde::Serialize;
use ts_rs::TS;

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
