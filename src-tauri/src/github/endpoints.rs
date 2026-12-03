//! Endpoint constants and the API base.

pub const DEFAULT_API_BASE: &str = "https://api.github.com";
pub const USER_AGENT: &str = "GitSafe-Desktop";
pub const API_VERSION: &str = "2022-11-28";

/// The REST base. `GITSAFE_GITHUB_API_URL` lets a GitHub Enterprise deployment
/// point at its own host without a rebuild.
#[must_use]
pub fn api_base() -> String {
    if let Ok(value) = std::env::var("GITSAFE_GITHUB_API_URL") {
        let trimmed = value.trim().trim_end_matches('/');
        if !trimmed.is_empty() {
            return trimmed.to_owned();
        }
    }
    DEFAULT_API_BASE.to_owned()
}
