//! User settings commands.

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager, State};
use ts_rs::TS;

use crate::db::Db;
use crate::error::AppError;
use crate::settings::Settings;

/// The settings shape the frontend sees. `destination` is resolved to the
/// default when the stored value is empty.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[allow(
    clippy::struct_excessive_bools,
    reason = "settings are independent flags, not one state"
)]
pub struct SettingsView {
    pub destination: String,
    pub schedule_enabled: bool,
    pub schedule_interval_hours: u32,
    pub backup_on_launch: bool,
    pub notifications_enabled: bool,
    pub quiet_hours_from: u32,
    pub quiet_hours_to: u32,
    pub retention_per_repo: u32,
    pub close_to_tray: bool,
    pub autostart: bool,
    pub check_updates_on_launch: bool,
}

#[tauri::command]
pub fn settings_get(app: AppHandle, database: State<'_, Db>) -> Result<SettingsView, AppError> {
    let settings = Settings::load(&database)?;
    let destination = if settings.destination.trim().is_empty() {
        crate::paths::default_destination(&app)?
            .to_string_lossy()
            .into_owned()
    } else {
        settings.destination.clone()
    };

    Ok(SettingsView {
        destination,
        schedule_enabled: settings.schedule_enabled,
        schedule_interval_hours: settings.schedule_interval_hours,
        backup_on_launch: settings.backup_on_launch,
        notifications_enabled: settings.notifications_enabled,
        quiet_hours_from: settings.quiet_hours_from,
        quiet_hours_to: settings.quiet_hours_to,
        retention_per_repo: settings.retention_per_repo,
        close_to_tray: settings.close_to_tray,
        autostart: settings.autostart,
        check_updates_on_launch: settings.check_updates_on_launch,
    })
}

#[tauri::command]
pub fn settings_save(
    app: AppHandle,
    database: State<'_, Db>,
    settings: SettingsView,
) -> Result<(), AppError> {
    let model = Settings {
        destination: settings.destination.trim().to_owned(),
        schedule_enabled: settings.schedule_enabled,
        schedule_interval_hours: settings.schedule_interval_hours,
        backup_on_launch: settings.backup_on_launch,
        notifications_enabled: settings.notifications_enabled,
        quiet_hours_from: settings.quiet_hours_from,
        quiet_hours_to: settings.quiet_hours_to,
        retention_per_repo: settings.retention_per_repo,
        close_to_tray: settings.close_to_tray,
        autostart: settings.autostart,
        check_updates_on_launch: settings.check_updates_on_launch,
    };
    model.save(&database)?;

    // Side effects the settings imply.
    if let Some(shell) = app.try_state::<crate::state::ShellState>() {
        shell
            .close_to_tray
            .store(settings.close_to_tray, std::sync::atomic::Ordering::Relaxed);
    }
    apply_autostart(&app, settings.autostart);

    Ok(())
}

fn apply_autostart(app: &AppHandle, enabled: bool) {
    use tauri_plugin_autostart::ManagerExt;

    let autolaunch = app.autolaunch();
    let result = if enabled {
        autolaunch.enable()
    } else {
        autolaunch.disable()
    };
    if let Err(error) = result {
        tracing::warn!(%error, "could not change the autostart setting");
    }
}
