//! Types that cross the Rust → TypeScript boundary for authentication.
//!
//! Exported to `src/lib/bindings/` by `ts-rs`; the frontend imports them rather
//! than redeclaring them.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// A signed-in user.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "../../src/lib/bindings/")]
pub struct AuthSession {
    pub login: String,
    pub avatar_url: String,
    pub display_name: String,
    pub scopes: Vec<String>,
}

/// Where the sign-in flow currently is.
///
/// A discriminated union so the UI can exhaustively match on `phase` instead of
/// guessing from a pile of booleans.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(
    tag = "phase",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
#[ts(export, export_to = "../../src/lib/bindings/")]
pub enum AuthState {
    /// No token, or the token was rejected and cleared.
    SignedOut,

    /// Asking GitHub for a device code.
    RequestingCode,

    /// Waiting for the user to enter `user_code` in their browser.
    AwaitingUser {
        user_code: String,
        verification_uri: String,
        expires_at: DateTime<Utc>,
    },

    /// The user has been to the browser; polling for the result.
    Polling {
        user_code: String,
        verification_uri: String,
        expires_at: DateTime<Utc>,
    },

    /// A usable session exists.
    Authorized { session: AuthSession },

    /// The user clicked "cancel" on GitHub's page.
    Denied,

    /// The device code expired before the user finished.
    Expired,

    /// Anything else. `code` is a stable `AppError` discriminator.
    Failed { code: String, message: String },
}

impl AuthState {
    #[must_use]
    pub fn failed(error: &crate::error::AppError) -> Self {
        Self::Failed {
            code: error.code().to_owned(),
            message: error.to_string(),
        }
    }

    /// Whether this state means "there is a usable session".
    #[must_use]
    pub fn session(&self) -> Option<&AuthSession> {
        match self {
            Self::Authorized { session } => Some(session),
            _ => None,
        }
    }
}

/// What the frontend receives: whether sign-in is possible at all, and where the
/// flow is.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "../../src/lib/bindings/")]
pub struct AuthSnapshot {
    pub configured: bool,
    pub state: AuthState,
}

impl AuthSnapshot {
    #[must_use]
    pub fn new(configured: bool, state: AuthState) -> Self {
        Self { configured, state }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::AppError;

    #[test]
    fn failed_state_carries_the_stable_code() {
        let state = AuthState::failed(&AppError::AuthDenied);
        assert_eq!(
            state,
            AuthState::Failed {
                code: "auth_denied".to_owned(),
                message: "authorization was denied".to_owned(),
            }
        );
    }

    #[test]
    fn only_authorized_reports_a_session() {
        assert!(AuthState::SignedOut.session().is_none());
        let session = AuthSession {
            login: "octocat".to_owned(),
            avatar_url: String::new(),
            display_name: String::new(),
            scopes: vec!["repo".to_owned()],
        };
        assert!(AuthState::Authorized {
            session: session.clone()
        }
        .session()
        .is_some());
    }
}
