//! Backup execution commands.

use std::path::PathBuf;
use std::sync::Arc;

use chrono::Utc;
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};
use ts_rs::TS;

use crate::auth::AuthService;
use crate::backup::{self, BackupArtifact, BackupManager, BackupRequest};
use crate::db::{self, Db};
use crate::error::AppError;
use crate::redact;

pub const BACKUP_PROGRESS_EVENT: &str = "backup://progress";
pub const BACKUP_FINISHED_EVENT: &str = "backup://finished";

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "../../src/lib/bindings/")]
pub struct BackupJob {
    #[ts(type = "number")]
    pub backup_id: i64,
    #[ts(type = "number")]
    pub github_id: i64,
    pub full_name: String,
    pub status: String,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "../../src/lib/bindings/")]
pub struct BackupProgress {
    #[ts(type = "number")]
    pub github_id: i64,
    pub phase: String,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "../../src/lib/bindings/")]
pub struct BackupFinished {
    #[ts(type = "number")]
    pub github_id: i64,
    pub status: String,
    pub bundle_name: Option<String>,
    #[ts(type = "number")]
    pub size_bytes: i64,
    pub sha256: Option<String>,
    pub error: Option<String>,
}

/// Starts a local backup for one repository. Returns immediately; progress and
/// completion arrive as `backup://progress` and `backup://finished` events.
#[tauri::command]
pub async fn backup_start(
    app: AppHandle,
    auth: State<'_, Arc<AuthService>>,
    database: State<'_, Db>,
    manager: State<'_, Arc<BackupManager>>,
    github_id: i64,
) -> Result<BackupJob, AppError> {
    let token = auth.access_token()?.ok_or(AppError::AuthRequired)?;
    let database = database.inner().clone();
    let manager = Arc::clone(&*manager);

    let repository = {
        let conn = database.connection()?;
        db::repos::get(&conn, github_id)?.ok_or(AppError::NotFound)?
    };

    if should_skip(&database, &repository)? {
        let finished = BackupFinished {
            github_id,
            status: "skipped".to_owned(),
            bundle_name: None,
            size_bytes: 0,
            sha256: None,
            error: None,
        };
        emit_finished(&app, &finished);
        return Ok(BackupJob {
            backup_id: 0,
            github_id,
            full_name: repository.full_name,
            status: "skipped".to_owned(),
        });
    }

    let destination = resolve_destination(&app, &database)?;
    let cancel = manager.begin(github_id)?;

    let backup_id = match start_row(&database, github_id) {
        Ok(id) => id,
        Err(error) => {
            manager.finish(github_id);
            return Err(error);
        }
    };

    let job = BackupJob {
        backup_id,
        github_id,
        full_name: repository.full_name.clone(),
        status: "running".to_owned(),
    };

    let request = BackupRequest {
        full_name: repository.full_name,
        clone_url: repository.clone_url,
        token,
        destination,
    };

    tauri::async_runtime::spawn(run_job(
        app, manager, database, backup_id, github_id, request, cancel,
    ));

    Ok(job)
}

/// Signals a running backup to stop. Returns whether one was found.
#[tauri::command]
pub fn backup_cancel(manager: State<'_, Arc<BackupManager>>, github_id: i64) -> bool {
    manager.cancel(github_id)
}

async fn run_job(
    app: AppHandle,
    manager: Arc<BackupManager>,
    database: Db,
    backup_id: i64,
    github_id: i64,
    request: BackupRequest,
    cancel: tokio_util::sync::CancellationToken,
) {
    let permit = match manager.acquire().await {
        Ok(permit) => permit,
        Err(error) => {
            finish(&app, &database, backup_id, github_id, None, Some(error));
            manager.finish(github_id);
            return;
        }
    };

    let progress_app = app.clone();
    let progress = move |phase: &str| {
        let payload = BackupProgress {
            github_id,
            phase: phase.to_owned(),
        };
        if let Err(error) = progress_app.emit(BACKUP_PROGRESS_EVENT, &payload) {
            tracing::warn!(%error, "could not emit backup progress");
        }
    };

    let outcome = backup::run_backup(request, cancel, progress).await;
    drop(permit);

    match outcome {
        Ok(artifact) => finish(&app, &database, backup_id, github_id, Some(artifact), None),
        Err(error) => finish(&app, &database, backup_id, github_id, None, Some(error)),
    }
    manager.finish(github_id);
}

fn finish(
    app: &AppHandle,
    database: &Db,
    backup_id: i64,
    github_id: i64,
    artifact: Option<BackupArtifact>,
    error: Option<AppError>,
) {
    let status = match &error {
        None => "succeeded",
        Some(AppError::Cancelled) => "cancelled",
        Some(_) => "failed",
    };
    let message = error
        .as_ref()
        .map(|error| redact::redact(&error.to_string()));
    let size_bytes = artifact.as_ref().map_or(0, |artifact| {
        i64::try_from(artifact.size_bytes).unwrap_or(0)
    });

    let finished = BackupFinished {
        github_id,
        status: status.to_owned(),
        bundle_name: artifact
            .as_ref()
            .map(|artifact| artifact.bundle_name.clone()),
        size_bytes,
        sha256: artifact.as_ref().map(|artifact| artifact.sha256.clone()),
        error: message.clone(),
    };

    let outcome = db::models::BackupOutcome {
        status: status.to_owned(),
        finished_at: Utc::now().to_rfc3339(),
        bundle_path: artifact
            .as_ref()
            .map(|artifact| artifact.bundle_path.to_string_lossy().into_owned()),
        size_bytes: artifact
            .as_ref()
            .and_then(|artifact| i64::try_from(artifact.size_bytes).ok()),
        sha256: artifact.as_ref().map(|artifact| artifact.sha256.clone()),
        commit_count: artifact
            .as_ref()
            .and_then(|artifact| i64::try_from(artifact.commit_count).ok()),
        error: message,
    };

    if let Ok(conn) = database.connection() {
        if let Err(error) = db::backups::finish(&conn, backup_id, &outcome) {
            tracing::warn!(%error, "could not record the backup outcome");
        }
    }

    emit_finished(app, &finished);
}

fn emit_finished(app: &AppHandle, finished: &BackupFinished) {
    if let Err(error) = app.emit(BACKUP_FINISHED_EVENT, finished) {
        tracing::warn!(%error, "could not emit backup finished");
    }
}

/// Skips a repository with no pushes since its last successful backup.
fn should_skip(database: &Db, repository: &db::models::Repository) -> Result<bool, AppError> {
    let Some(pushed_at) = repository.pushed_at.as_deref() else {
        return Ok(false);
    };
    let Ok(pushed) = chrono::DateTime::parse_from_rfc3339(pushed_at) else {
        return Ok(false);
    };

    let conn = database.connection()?;
    let Some(latest) = db::backups::latest_for_repo(&conn, repository.github_id)? else {
        return Ok(false);
    };
    if latest.status != "succeeded" {
        return Ok(false);
    }

    let Some(finished_at) = latest.finished_at.as_deref() else {
        return Ok(false);
    };
    let Ok(finished) = chrono::DateTime::parse_from_rfc3339(finished_at) else {
        return Ok(false);
    };

    Ok(pushed <= finished)
}

fn start_row(database: &Db, github_id: i64) -> Result<i64, AppError> {
    let conn = database.connection()?;
    db::backups::start(
        &conn,
        &db::models::NewBackup {
            github_id,
            destination: "local".to_owned(),
            status: "running".to_owned(),
            started_at: Utc::now().to_rfc3339(),
            bundle_name: None,
        },
    )
}

fn resolve_destination(app: &AppHandle, database: &Db) -> Result<PathBuf, AppError> {
    let conn = database.connection()?;
    if let Some(configured) = db::settings::get(&conn, "destination")? {
        let trimmed = configured.trim();
        if !trimmed.is_empty() {
            return Ok(PathBuf::from(trimmed));
        }
    }

    let base = app
        .path()
        .app_data_dir()
        .map_err(|error| AppError::Config(format!("cannot resolve the data directory: {error}")))?;
    Ok(base.join("backups"))
}
