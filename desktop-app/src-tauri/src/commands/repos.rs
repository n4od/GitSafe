//! Repository listing commands.

use std::sync::Arc;

use serde::Serialize;
use tauri::State;
use ts_rs::TS;

use crate::auth::AuthService;
use crate::db::{self, Db};
use crate::error::AppError;
use crate::github::{GitHubClient, Repository};

/// The repository shape the frontend sees.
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
}

impl From<db::models::Repository> for RepositoryView {
    fn from(repository: db::models::Repository) -> Self {
        Self {
            github_id: repository.github_id,
            full_name: repository.full_name,
            private: repository.private,
            fork: repository.fork,
            archived: repository.archived,
            default_branch: repository.default_branch,
            size_kb: repository.size_kb,
            pushed_at: repository.pushed_at,
            selected: repository.selected,
            last_error: repository.last_error,
        }
    }
}

/// Reads the cached repository list.
#[tauri::command]
pub fn repos_list(database: State<'_, Db>) -> Result<Vec<RepositoryView>, AppError> {
    let conn = database.connection()?;
    let repositories = db::repos::list(&conn)?;
    Ok(repositories.into_iter().map(RepositoryView::from).collect())
}

/// Fetches every accessible repository from GitHub, refreshes the cache, and
/// returns the refreshed list.
#[tauri::command]
pub async fn repos_available(
    auth: State<'_, Arc<AuthService>>,
    database: State<'_, Db>,
    client: State<'_, GitHubClient>,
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

    let repositories = database.with_connection(db::repos::list).await?;
    Ok(repositories.into_iter().map(RepositoryView::from).collect())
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
