//! Minimal GitHub REST client.
//!
//! For authentication we only need the viewer's identity. The repository
//! listing and rate-budget work arrive in M4.

use std::time::Duration;

use reqwest::StatusCode;
use serde::Deserialize;

use crate::error::AppError;

const API_BASE: &str = "https://api.github.com";
const USER_AGENT: &str = "GitSafe-Desktop";
const API_VERSION: &str = "2022-11-28";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Identity {
    pub id: i64,
    pub login: String,
    pub name: String,
    pub avatar_url: String,
}

#[derive(Debug, Deserialize)]
struct UserResponse {
    id: i64,
    login: String,
    name: Option<String>,
    avatar_url: String,
}

/// `GET /user` — who the token belongs to, and whether it still works.
pub async fn fetch_identity(access_token: &str) -> Result<Identity, AppError> {
    let http = reqwest::Client::builder()
        .user_agent(USER_AGENT)
        .timeout(Duration::from_secs(30))
        .build()
        .map_err(|error| AppError::Config(format!("cannot build the HTTP client: {error}")))?;

    let response = http
        .get(format!("{API_BASE}/user"))
        .header(reqwest::header::ACCEPT, "application/vnd.github+json")
        .header("X-GitHub-Api-Version", API_VERSION)
        .bearer_auth(access_token)
        .send()
        .await
        .map_err(|error| AppError::network(error, true))?;

    let status = response.status();
    match status {
        StatusCode::UNAUTHORIZED => return Err(AppError::TokenRevoked),
        StatusCode::FORBIDDEN => return Err(AppError::Forbidden { scope: None }),
        _ if !status.is_success() => {
            return Err(AppError::Internal(format!(
                "GitHub /user returned {status}"
            )));
        }
        _ => {}
    }

    let user: UserResponse = response
        .json()
        .await
        .map_err(|error| AppError::network(error, true))?;

    Ok(Identity {
        id: user.id,
        login: user.login,
        name: user.name.unwrap_or_default(),
        avatar_url: user.avatar_url,
    })
}
