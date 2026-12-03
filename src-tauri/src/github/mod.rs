//! GitHub REST client.
//!
//! The webview never speaks HTTP; everything goes through this module. The
//! client carries an `ETag` cache and records the rate-limit headers of every
//! response.

pub mod budget;
pub mod client;
pub mod endpoints;
pub mod etag;
pub mod models;

pub use client::GitHubClient;
pub use models::{Identity, Repository};

use crate::error::AppError;

/// Convenience for callers that only need the authenticated viewer.
pub async fn fetch_identity(access_token: &str) -> Result<Identity, AppError> {
    GitHubClient::new()?.fetch_identity(access_token).await
}
