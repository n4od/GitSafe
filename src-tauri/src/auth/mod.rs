//! GitHub authentication: OAuth device flow and token custody.
//!
//! The device flow exists so no client secret is shipped in the binary: the app
//! asks GitHub for a device code, the user approves it in a browser, and the app
//! polls until GitHub hands over an access token.

pub mod device_flow;
pub mod service;
pub mod token_store;
pub mod types;

pub use service::{AuthService, AUTH_STATE_EVENT};
pub use token_store::{KeyringStore, MemoryStore, StoredToken, TokenStore};
pub use types::{AuthSession, AuthSnapshot, AuthState};

/// Resolves the GitHub OAuth client id.
///
/// A client id is not a secret — it identifies the app, not the user — but it is
/// still not hardcoded, because every deployment points at its own registration.
/// Runtime beats compile-time so a packaged build can be repointed without a
/// rebuild.
#[must_use]
pub fn configured_client_id() -> Option<String> {
    if let Ok(value) = std::env::var("GITSAFE_GITHUB_CLIENT_ID") {
        let value = value.trim().to_owned();
        if !value.is_empty() {
            return Some(value);
        }
    }

    option_env!("GITSAFE_GITHUB_CLIENT_ID")
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
}

/// Scopes requested during the device flow.
///
/// `repo` is required to reach private repositories with an OAuth App. Runtime
/// beats compile-time for the same reason as the client id: a packaged build
/// never sees the shell environment.
#[must_use]
pub fn configured_scopes() -> Vec<String> {
    if let Ok(value) = std::env::var("GITSAFE_GITHUB_SCOPES") {
        let parsed = parse_scopes(&value);
        if !parsed.is_empty() {
            return parsed;
        }
    }

    let compiled = option_env!("GITSAFE_GITHUB_SCOPES").map(parse_scopes);
    match compiled {
        Some(scopes) if !scopes.is_empty() => scopes,
        _ => vec!["repo".to_owned()],
    }
}

/// `"repo workflow"`, `"repo,workflow"` and `"repo"` all parse the same way.
fn parse_scopes(value: &str) -> Vec<String> {
    value
        .split([',', ' '])
        .filter(|part| !part.is_empty())
        .map(str::to_owned)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_space_and_comma_separated_scopes() {
        assert_eq!(parse_scopes("repo workflow"), vec!["repo", "workflow"]);
        assert_eq!(parse_scopes("repo,workflow"), vec!["repo", "workflow"]);
        assert_eq!(parse_scopes("  repo "), vec!["repo"]);
        assert!(parse_scopes("   ").is_empty());
    }
}
