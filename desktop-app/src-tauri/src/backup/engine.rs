//! Orchestrates one backup: temp dir, clone, bundle, hash, atomic move.

use std::path::{Path, PathBuf};

use chrono::Utc;
use tokio_util::sync::CancellationToken;

use crate::error::AppError;

use super::{git, hash, naming};

pub struct BackupRequest {
    pub full_name: String,
    pub clone_url: String,
    pub token: String,
    pub destination: PathBuf,
}

pub struct BackupArtifact {
    pub bundle_name: String,
    pub bundle_path: PathBuf,
    pub size_bytes: u64,
    pub sha256: String,
    pub commit_count: u64,
}

/// Runs a backup on the blocking pool. `on_phase` receives `cloning`,
/// `bundling`, `hashing` and `moving` as the job progresses.
pub async fn run_backup<F>(
    request: BackupRequest,
    cancel: CancellationToken,
    on_phase: F,
) -> Result<BackupArtifact, AppError>
where
    F: Fn(&str) + Send + 'static,
{
    tokio::task::spawn_blocking(move || blocking_backup(&request, &cancel, &on_phase))
        .await
        .map_err(|error| AppError::Internal(format!("backup task failed: {error}")))?
}

fn blocking_backup<F>(
    request: &BackupRequest,
    cancel: &CancellationToken,
    on_phase: &F,
) -> Result<BackupArtifact, AppError>
where
    F: Fn(&str),
{
    let bundle_name = naming::bundle_name(&request.full_name, Utc::now()).ok_or_else(|| {
        AppError::Config(format!("invalid repository name: {}", request.full_name))
    })?;

    let temp = tempfile::Builder::new()
        .prefix("gitsafe-job-")
        .tempdir()
        .map_err(|error| {
            AppError::Internal(format!("cannot create a temporary directory: {error}"))
        })?;
    let home = temp.path();
    let mirror = home.join("mirror.git");

    on_phase("cloning");
    git::mirror_clone(&request.clone_url, &request.token, &mirror, home, cancel)?;

    on_phase("bundling");
    let staged = home.join(&bundle_name);
    let commit_count = git::create_bundle(&mirror, &staged, &request.token, home, cancel)?;

    on_phase("hashing");
    let size_bytes = std::fs::metadata(&staged)
        .map_err(|error| AppError::Internal(format!("cannot stat the bundle: {error}")))?
        .len();
    let sha256 = hash::sha256_file(&staged)?;

    on_phase("moving");
    std::fs::create_dir_all(&request.destination).map_err(|error| {
        AppError::Internal(format!(
            "cannot create the destination {}: {error}",
            request.destination.display()
        ))
    })?;
    let final_path = request.destination.join(&bundle_name);
    move_file(&staged, &final_path)?;

    Ok(BackupArtifact {
        bundle_name,
        bundle_path: final_path,
        size_bytes,
        sha256,
        commit_count,
    })
}

/// Renames when possible; falls back to copy+remove across volumes.
fn move_file(from: &Path, to: &Path) -> Result<(), AppError> {
    match std::fs::rename(from, to) {
        Ok(()) => Ok(()),
        Err(rename_error) => {
            std::fs::copy(from, to).map_err(|copy_error| {
                AppError::Internal(format!(
                    "cannot move the bundle ({rename_error}); copy also failed: {copy_error}"
                ))
            })?;
            std::fs::remove_file(from).map_err(|error| {
                AppError::Internal(format!("cannot remove the staged bundle: {error}"))
            })
        }
    }
}
