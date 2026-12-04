//! In-app updates: notice a newer release, and install it when asked.
//!
//! The check runs in Rust, not the webview: the gating setting lives with the
//! other settings, and the webview may not be ready when the launch check
//! finishes. The result is both emitted as an event and remembered in
//! [`LastCheck`], so a result that arrives while the window is still loading is
//! not lost.

use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_updater::{Update, UpdaterExt};
use ts_rs::TS;

use crate::error::AppError;

/// Emitted when a check finds a newer release.
pub const UPDATE_AVAILABLE_EVENT: &str = "update://available";

/// Emitted while an update downloads, with bytes received so far.
pub const UPDATE_PROGRESS_EVENT: &str = "update://progress";

/// Emitted once the download is verified and the installer takes over.
pub const UPDATE_INSTALLING_EVENT: &str = "update://installing";

/// How many bytes must arrive between progress events. The download callback
/// fires once per network chunk, which for a large installer is thousands of
/// times; reporting every one would flood the IPC.
const PROGRESS_STEP: u64 = 256 * 1024;

/// What a check found, shaped for the frontend.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "../../src/lib/bindings/")]
pub struct UpdateInfo {
    /// The newer version, without a leading `v`.
    pub version: String,
    /// The manifest's notes, which are the body of the release.
    pub notes: Option<String>,
    /// The release's own `pub_date`, passed through unchanged.
    pub date: Option<String>,
}

/// How far an update download has got, shaped for the frontend.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "../../src/lib/bindings/")]
pub struct UpdateProgress {
    /// Bytes received so far.
    #[ts(type = "number")]
    pub downloaded: u64,
    /// The payload's size as sent in `Content-Length`, when the server gave one.
    /// `None` means the UI should show that something is happening, not a
    /// percentage it cannot honestly compute.
    #[ts(type = "number | null")]
    pub total: Option<u64>,
}

/// The most recent check result.
///
/// The two halves of a launch race each other: the check starts during bootstrap
/// and needs a network round trip, while the webview is still loading. The
/// frontend subscribes to the event and *then* reads this, so a result that
/// arrived in between is not lost.
#[derive(Default)]
pub struct LastCheck {
    available: Mutex<Option<UpdateInfo>>,
}

impl LastCheck {
    /// `None` covers both "nothing newer" and "no check has finished yet". The UI
    /// does not need to tell those apart: either way there is nothing to offer.
    #[must_use]
    pub fn current(&self) -> Option<UpdateInfo> {
        self.available.lock().ok().and_then(|guard| guard.clone())
    }

    fn record(&self, found: Option<UpdateInfo>) {
        if let Ok(mut guard) = self.available.lock() {
            *guard = found;
        }
    }
}

/// Asks the updater endpoint whether a newer release exists.
pub async fn check(app: &AppHandle) -> Result<Option<UpdateInfo>, AppError> {
    let update = app
        .updater()
        .map_err(|error| AppError::update_check(&error, is_transient(&error)))?
        .check()
        .await
        .map_err(|error| AppError::update_check(&error, is_transient(&error)))?;

    let found = update.as_ref().map(describe);

    // Recorded even when the answer is "nothing newer", so `pending` means "the
    // last answer", not "the last time something was found".
    if let Some(state) = app.try_state::<LastCheck>() {
        state.record(found.clone());
    }

    Ok(found)
}

/// The last check's answer, if one has finished this session.
#[must_use]
pub fn pending(app: &AppHandle) -> Option<UpdateInfo> {
    app.try_state::<LastCheck>()
        .and_then(|state| state.current())
}

/// Runs a check off the main thread and reports it by event.
pub fn spawn_launch_check(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        match check(&app).await {
            Ok(Some(info)) => {
                if let Err(error) = app.emit(UPDATE_AVAILABLE_EVENT, &info) {
                    tracing::warn!(%error, "could not emit the update event");
                }
            }
            Ok(None) => tracing::debug!("no update available at launch"),
            Err(error) => tracing::debug!(%error, "the launch update check failed"),
        }
    });
}

/// Downloads and installs the newer release, then restarts.
pub async fn install(app: &AppHandle) -> Result<(), AppError> {
    // Checked again rather than remembered. It is one small request, and
    // re-reading the manifest is what makes a stale UI harmless: if the release
    // moved on, this installs the newer one instead of failing on a signature
    // that no longer matches.
    let update = app
        .updater()
        .map_err(AppError::update_install)?
        .check()
        .await
        .map_err(AppError::update_install)?
        .ok_or_else(|| AppError::Config("there is no newer release to install".to_owned()))?;

    // Report every `PROGRESS_STEP` bytes, plus the first chunk and the final
    // one, so the bar starts moving at once and reaches 100%.
    let mut downloaded: u64 = 0;
    let mut reported: u64 = 0;

    update
        .download_and_install(
            |chunk_length, total| {
                downloaded = downloaded.saturating_add(chunk_length as u64);
                let finished = total.is_some_and(|total| downloaded >= total);
                if reported == 0 || downloaded.saturating_sub(reported) >= PROGRESS_STEP || finished
                {
                    reported = downloaded;
                    let progress = UpdateProgress { downloaded, total };
                    if let Err(error) = app.emit(UPDATE_PROGRESS_EVENT, &progress) {
                        tracing::warn!(%error, "could not emit update progress");
                    }
                }
            },
            || {
                // The bytes are verified before this runs; the installer is about
                // to take over. Tell the UI the download is done.
                if let Err(error) = app.emit(UPDATE_INSTALLING_EVENT, ()) {
                    tracing::warn!(%error, "could not emit the installing event");
                }
            },
        )
        .await
        .map_err(AppError::update_install)?;

    // On Windows this line is never reached: the NSIS installer has taken the
    // process down. Everywhere else nothing restarts the app for us.
    app.restart();
}

fn describe(update: &Update) -> UpdateInfo {
    UpdateInfo {
        version: update.version.clone(),
        notes: update.body.clone(),
        date: update
            .raw_json
            .get("pub_date")
            .and_then(serde_json::Value::as_str)
            .map(str::to_owned),
    }
}

/// Whether the same call could succeed if it were simply repeated.
///
/// `#[non_exhaustive]`, so this needs a catch-all. The split is *transport*
/// versus *answer*: a request that never arrived is worth asking again for,
/// while an unsupported platform or a mismatched signature is a result.
#[must_use]
pub fn is_transient(error: &tauri_plugin_updater::Error) -> bool {
    use tauri_plugin_updater::Error as UpdaterError;

    matches!(
        error,
        UpdaterError::Reqwest(_)
            | UpdaterError::Network(_)
            | UpdaterError::Http(_)
            | UpdaterError::Io(_)
            | UpdaterError::ReleaseNotFound
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn remembers_an_answer() {
        let state = LastCheck::default();
        assert!(state.current().is_none());
        let info = UpdateInfo {
            version: "1.2.3".to_owned(),
            notes: Some("notes".to_owned()),
            date: None,
        };
        state.record(Some(info.clone()));
        assert_eq!(state.current(), Some(info));
    }

    #[test]
    fn clears_when_nothing_is_newer() {
        let state = LastCheck::default();
        state.record(Some(UpdateInfo {
            version: "1.2.3".to_owned(),
            notes: None,
            date: None,
        }));
        // A later check that finds nothing must clear a withdrawn offer.
        state.record(None);
        assert!(state.current().is_none());
    }
}
