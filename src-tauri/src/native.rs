//! Native surfaces that are not the webview: OS notifications.

use chrono::{Local, Timelike};
use tauri::{AppHandle, Manager};
use tauri_plugin_notification::NotificationExt;

use crate::commands::backup::BackupFinished;
use crate::db::Db;
use crate::settings::{in_quiet_hours, Settings};

/// Sends an OS notification for a finished backup, unless notifications are off
/// or the local time is inside the quiet window.
pub fn notify_backup(app: &AppHandle, finished: &BackupFinished) {
    if finished.status != "succeeded" && finished.status != "failed" {
        return;
    }

    let Some(db) = app.try_state::<Db>() else {
        return;
    };
    let Ok(settings) = Settings::load(&db) else {
        return;
    };
    if !settings.notifications_enabled {
        return;
    }
    if in_quiet_hours(
        settings.quiet_hours_from,
        settings.quiet_hours_to,
        Local::now().hour(),
    ) {
        return;
    }

    let (title, body) = if finished.status == "succeeded" {
        (
            "GitSafe backup complete",
            format!(
                "{} ({})",
                finished.bundle_name.as_deref().unwrap_or("bundle"),
                human_size(finished.size_bytes)
            ),
        )
    } else {
        (
            "GitSafe backup failed",
            finished
                .error
                .clone()
                .unwrap_or_else(|| "See the log for details.".to_owned()),
        )
    };

    if let Err(error) = app.notification().builder().title(title).body(body).show() {
        tracing::warn!(%error, "could not show a notification");
    }
}

#[allow(clippy::cast_precision_loss)]
fn human_size(bytes: i64) -> String {
    let bytes = u64::try_from(bytes.max(0)).unwrap_or(0);
    if bytes >= 1024 * 1024 {
        format!("{:.1} MB", bytes as f64 / (1024.0 * 1024.0))
    } else if bytes >= 1024 {
        format!("{:.1} KB", bytes as f64 / 1024.0)
    } else {
        format!("{bytes} B")
    }
}
