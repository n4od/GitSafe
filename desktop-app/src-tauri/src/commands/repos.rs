//! Repository listing commands.

use std::sync::Arc;

use serde::Serialize;
use tauri::State;
use ts_rs::TS;

use crate::auth::AuthService;
use crate::db::{self, Db};
use crate::error::AppError;
use crate::github::{GitHubClient, Repository};

/// The repository shape the frontend sees, including its last backup.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[allow(
    clippy::struct_excessive_bools,
    reason = "a repository view mirrors GitHub's independent boolean flags, not one state"
)]
pub struct RepositoryView {
    #[ts(type = "number")]
    pub github_id: i64,
    pub full_name: String,
    pub private: bool,
    pub fork: bool,
    pub archived: bool,
    pub default_branch: String,
    #[ts(type = "number")]
    pub size_kb: i64,
    pub pushed_at: Option<String>,
    pub selected: bool,
    pub last_error: Option<String>,
    pub last_backup_status: Option<String>,
    pub last_backup_at: Option<String>,
}

/// Reads the cached repository list with each repository's last backup.
#[tauri::command]
pub fn repos_list(database: State<'_, Db>) -> Result<Vec<RepositoryView>, AppError> {
    views(&database)
}

/// Fetches every accessible repository from GitHub and refreshes the cache.
#[tauri::command]
pub async fn repos_available(
    auth: State<'_, Arc<AuthService>>,
    database: State<'_, Db>,
    client: State<'_, GitHubClient>,
) -> Result<Vec<RepositoryView>, AppError> {
    refresh(&auth, &database, &client).await
}

/// Alias of [`repos_available`], kept for the roadmap's command name.
#[tauri::command]
pub async fn repos_refresh(
    auth: State<'_, Arc<AuthService>>,
    database: State<'_, Db>,
    client: State<'_, GitHubClient>,
) -> Result<Vec<RepositoryView>, AppError> {
    refresh(&auth, &database, &client).await
}

/// Marks a repository as one the user wants backed up.
#[tauri::command]
pub fn repos_set_selected(
    database: State<'_, Db>,
    github_id: i64,
    selected: bool,
) -> Result<(), AppError> {
    let conn = database.connection()?;
    db::repos::set_selected(&conn, github_id, selected)
}

async fn refresh(
    auth: &State<'_, Arc<AuthService>>,
    database: &State<'_, Db>,
    client: &State<'_, GitHubClient>,
) -> Result<Vec<RepositoryView>, AppError> {
    let token = auth.access_token()?.ok_or(AppError::AuthRequired)?;
    let repositories = client.list_repositories(&token).await?;

    let database = database.inner().clone();
    database
        .with_connection(move |conn| {
            for repository in repositories {
                db::repos::upsert(conn, &to_row(repository))?;
            }
            Ok(())
        })
        .await?;

    views(&database)
}

fn views(database: &Db) -> Result<Vec<RepositoryView>, AppError> {
    let conn = database.connection()?;
    let repositories = db::repos::list(&conn)?;
    let latest = db::backups::latest_by_repo(&conn)?;

    Ok(repositories
        .into_iter()
        .map(|repository| to_view(&repository, latest.get(&repository.github_id)))
        .collect())
}

fn to_view(
    repository: &db::models::Repository,
    latest: Option<&db::models::Backup>,
) -> RepositoryView {
    RepositoryView {
        github_id: repository.github_id,
        full_name: repository.full_name.clone(),
        private: repository.private,
        fork: repository.fork,
        archived: repository.archived,
        default_branch: repository.default_branch.clone(),
        size_kb: repository.size_kb,
        pushed_at: repository.pushed_at.clone(),
        selected: repository.selected,
        last_error: repository.last_error.clone(),
        last_backup_status: latest.map(|backup| backup.status.clone()),
        last_backup_at: latest.and_then(|backup| backup.finished_at.clone()),
    }
}

fn to_row(repository: Repository) -> db::models::Repository {
    db::models::Repository {
        github_id: repository.id,
        owner: repository.owner.login,
        name: repository.name,
        full_name: repository.full_name,
        private: repository.private,
        fork: repository.fork,
        archived: repository.archived,
        default_branch: repository.default_branch.unwrap_or_default(),
        clone_url: repository.clone_url.unwrap_or_default(),
        size_kb: repository.size.unwrap_or_default(),
        pushed_at: repository.pushed_at,
        updated_at: repository.updated_at,
        selected: false,
        last_error: None,
    }
}
