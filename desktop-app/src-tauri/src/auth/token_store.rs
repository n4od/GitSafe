//! Where the GitHub token lives.
//!
//! Tokens go to the OS keychain (Windows Credential Manager, macOS Keychain,
//! Secret Service on Linux) and never to `SQLite`, a config file, or the frontend.
//! If the keychain is unreachable, [`MemoryStore`] offers session-only custody:
//! nothing is written to disk, so the token is gone when the process exits.

use std::sync::Mutex;

use serde::{Deserialize, Serialize};

use crate::error::AppError;

/// Everything needed to restore a sign-in, including the identity so a session
/// can be shown without re-reaching GitHub.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoredToken {
    pub access_token: String,
    /// Which GitHub app minted this token. A token's reach is a property of the
    /// issuing app, so repointing the client id must discard an old token.
    pub client_id: String,
    pub scopes: Vec<String>,
    pub login: String,
    pub display_name: String,
    pub avatar_url: String,
}

pub trait TokenStore: Send + Sync + 'static {
    /// Whether the backing store can be reached at all.
    fn probe(&self) -> Result<(), AppError>;

    fn load(&self) -> Result<Option<StoredToken>, AppError>;

    fn save(&self, token: &StoredToken) -> Result<(), AppError>;

    fn remove(&self) -> Result<(), AppError>;
}

const SERVICE: &str = "dev.gitsafe.desktop";
const ACCOUNT: &str = "github-token";
const PROBE_ACCOUNT: &str = "gitsafe-probe";

fn entry(account: &str) -> Result<keyring::Entry, AppError> {
    keyring::Entry::new(SERVICE, account).map_err(keyring_error)
}

fn keyring_error(error: keyring::Error) -> AppError {
    AppError::KeyringUnavailable(error.to_string())
}

/// The real store: the OS keychain.
pub struct KeyringStore;

impl KeyringStore {
    #[must_use]
    pub fn new() -> Self {
        Self
    }
}

impl Default for KeyringStore {
    fn default() -> Self {
        Self::new()
    }
}

impl TokenStore for KeyringStore {
    fn probe(&self) -> Result<(), AppError> {
        let probe = entry(PROBE_ACCOUNT)?;
        probe.set_password("probe").map_err(keyring_error)?;
        let got = probe.get_password().map_err(keyring_error)?;
        let _ = probe.delete_credential();
        if got != "probe" {
            return Err(AppError::KeyringUnavailable(
                "keychain read-back mismatch".to_owned(),
            ));
        }
        Ok(())
    }

    fn load(&self) -> Result<Option<StoredToken>, AppError> {
        match entry(ACCOUNT)?.get_password() {
            Ok(raw) => serde_json::from_str(&raw).map(Some).map_err(|error| {
                AppError::Internal(format!("the stored token is unreadable: {error}"))
            }),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(error) => Err(keyring_error(error)),
        }
    }

    fn save(&self, token: &StoredToken) -> Result<(), AppError> {
        let raw = serde_json::to_string(token)
            .map_err(|error| AppError::Internal(format!("cannot serialise the token: {error}")))?;
        entry(ACCOUNT)?.set_password(&raw).map_err(keyring_error)
    }

    fn remove(&self) -> Result<(), AppError> {
        match entry(ACCOUNT)?.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(error) => Err(keyring_error(error)),
        }
    }
}

/// Session-only store: nothing reaches the disk.
#[derive(Default)]
pub struct MemoryStore {
    token: Mutex<Option<StoredToken>>,
}

impl MemoryStore {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    fn poisoned() -> AppError {
        AppError::Internal("the token store was poisoned by an earlier panic".to_owned())
    }
}

impl TokenStore for MemoryStore {
    fn probe(&self) -> Result<(), AppError> {
        Ok(())
    }

    fn load(&self) -> Result<Option<StoredToken>, AppError> {
        Ok(self.token.lock().map_err(|_| Self::poisoned())?.clone())
    }

    fn save(&self, token: &StoredToken) -> Result<(), AppError> {
        *self.token.lock().map_err(|_| Self::poisoned())? = Some(token.clone());
        Ok(())
    }

    fn remove(&self) -> Result<(), AppError> {
        *self.token.lock().map_err(|_| Self::poisoned())? = None;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> StoredToken {
        StoredToken {
            access_token: "gho_secret".to_owned(),
            client_id: "Ov1".to_owned(),
            scopes: vec!["repo".to_owned()],
            login: "octocat".to_owned(),
            display_name: "The Octocat".to_owned(),
            avatar_url: "https://example.test/a.png".to_owned(),
        }
    }

    #[test]
    fn memory_store_round_trips_a_token() {
        let store = MemoryStore::new();
        assert!(store.load().expect("load").is_none());

        store.save(&sample()).expect("save");
        let loaded = store.load().expect("load").expect("some");
        assert_eq!(loaded.login, "octocat");
        assert_eq!(loaded.access_token, "gho_secret");

        store.remove().expect("remove");
        assert!(store.load().expect("load").is_none());
    }

    #[test]
    fn memory_store_probe_is_infallible() {
        assert!(MemoryStore::new().probe().is_ok());
    }
}
