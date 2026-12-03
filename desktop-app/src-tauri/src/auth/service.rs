//! Auth orchestration: the device-flow polling loop, token persistence and the
//! `auth://state` event.

use std::sync::{Arc, Mutex};

use tauri::{AppHandle, Emitter};
use tauri_plugin_opener::OpenerExt;
use tokio_util::sync::CancellationToken;

use super::device_flow::{
    DeviceCodeGrant, DeviceFlowClient, PollOutcome, PollRetries, PollSchedule, TokenResponse,
};
use super::token_store::{StoredToken, TokenStore};
use super::types::{AuthSession, AuthSnapshot, AuthState};
use crate::error::AppError;
use crate::github;

/// Event emitted whenever the auth state changes.
pub const AUTH_STATE_EVENT: &str = "auth://state";

struct ActiveFlow {
    cancel: CancellationToken,
}

/// Owns the sign-in state machine. Managed by Tauri as an `Arc`.
pub struct AuthService {
    store: Arc<dyn TokenStore>,
    snapshot: Mutex<AuthSnapshot>,
    flow: Mutex<Option<ActiveFlow>>,
}

impl AuthService {
    #[must_use]
    pub fn new(store: Arc<dyn TokenStore>) -> Self {
        let configured = super::configured_client_id().is_some();
        Self {
            store,
            snapshot: Mutex::new(AuthSnapshot::new(configured, AuthState::SignedOut)),
            flow: Mutex::new(None),
        }
    }

    #[must_use]
    pub fn snapshot(&self) -> AuthSnapshot {
        self.snapshot
            .lock()
            .expect("auth snapshot mutex poisoned")
            .clone()
    }

    fn snapshot_mutex(&self) -> std::sync::MutexGuard<'_, AuthSnapshot> {
        self.snapshot.lock().expect("auth snapshot mutex poisoned")
    }

    fn flow_mutex(&self) -> std::sync::MutexGuard<'_, Option<ActiveFlow>> {
        self.flow.lock().expect("auth flow mutex poisoned")
    }

    fn publish(&self, app: &AppHandle, state: AuthState) {
        let snapshot = AuthSnapshot::new(super::configured_client_id().is_some(), state);
        *self.snapshot_mutex() = snapshot.clone();
        if let Err(error) = app.emit(AUTH_STATE_EVENT, &snapshot) {
            tracing::warn!(%error, "could not emit the auth state");
        }
    }

    /// Step one: request a device code, tell the UI, and start polling.
    pub async fn start(self: &Arc<Self>, app: AppHandle) -> Result<AuthSnapshot, AppError> {
        let client_id = super::configured_client_id().ok_or_else(|| {
            AppError::Config(
                "No GitHub client id is configured. Set GITSAFE_GITHUB_CLIENT_ID to the Client \
                 ID of an OAuth App with device flow enabled."
                    .to_owned(),
            )
        })?;
        let scopes = super::configured_scopes();

        self.cancel_active_flow();

        self.publish(&app, AuthState::RequestingCode);

        let client = DeviceFlowClient::new()?;
        let grant = client.request_device_code(&client_id, &scopes).await?;

        // Opening from Rust needs no webview scope, and means the browser opens
        // as soon as the code exists rather than waiting for a second click.
        if let Err(error) = app.opener().open_url(&grant.verification_uri, None::<&str>) {
            tracing::warn!(%error, "could not open the verification page");
        }

        let cancel = CancellationToken::new();
        *self.flow_mutex() = Some(ActiveFlow {
            cancel: cancel.clone(),
        });

        self.publish(
            &app,
            AuthState::AwaitingUser {
                user_code: grant.user_code.clone(),
                verification_uri: grant.verification_uri.clone(),
                expires_at: grant.expires_at,
            },
        );

        let service = Arc::clone(self);
        let task_app = app.clone();
        tauri::async_runtime::spawn(async move {
            service
                .poll(task_app, client, client_id, grant, cancel)
                .await;
        });

        Ok(self.snapshot())
    }

    async fn poll(
        self: Arc<Self>,
        app: AppHandle,
        client: DeviceFlowClient,
        client_id: String,
        grant: DeviceCodeGrant,
        cancel: CancellationToken,
    ) {
        let mut schedule = PollSchedule::new(grant.interval);
        let mut retries = PollRetries::default();

        loop {
            if chrono::Utc::now() >= grant.expires_at {
                self.publish(&app, AuthState::Expired);
                return;
            }

            self.publish(
                &app,
                AuthState::Polling {
                    user_code: grant.user_code.clone(),
                    verification_uri: grant.verification_uri.clone(),
                    expires_at: grant.expires_at,
                },
            );

            match client
                .poll_device_code(&client_id, &grant.device_code)
                .await
            {
                Ok(PollOutcome::Granted(tokens)) => {
                    self.complete(&app, &client_id, *tokens).await;
                    return;
                }
                Ok(PollOutcome::Pending) => retries.reset(),
                Ok(PollOutcome::SlowDown) => {
                    schedule.slow_down();
                    retries.reset();
                    tracing::debug!(interval = ?schedule.interval(), "github asked us to slow down");
                }
                Err(AppError::AuthDenied) => {
                    self.publish(&app, AuthState::Denied);
                    return;
                }
                Err(AppError::AuthExpired) => {
                    self.publish(&app, AuthState::Expired);
                    return;
                }
                Err(error) if error.retryable() && retries.record_failure() => {
                    tracing::warn!(
                        %error,
                        consecutive = retries.consecutive(),
                        "transient error while polling; the device code is still valid"
                    );
                }
                Err(error) => {
                    self.publish(&app, AuthState::failed(&error));
                    return;
                }
            }

            // Sleep after each attempt, interruptibly: the user must be able to
            // abandon a flow that is waiting on a code they never entered.
            tokio::select! {
                () = cancel.cancelled() => {
                    self.publish(&app, AuthState::SignedOut);
                    return;
                }
                () = tokio::time::sleep(schedule.interval()) => {}
            }
        }
    }

    async fn complete(&self, app: &AppHandle, client_id: &str, tokens: TokenResponse) {
        let identity = match github::fetch_identity(&tokens.access_token).await {
            Ok(identity) => identity,
            Err(error) => {
                self.publish(app, AuthState::failed(&error));
                return;
            }
        };

        let stored = StoredToken {
            access_token: tokens.access_token,
            client_id: client_id.to_owned(),
            scopes: tokens.scopes.clone(),
            login: identity.login.clone(),
            display_name: identity.name.clone(),
            avatar_url: identity.avatar_url.clone(),
        };
        if let Err(error) = self.store.save(&stored) {
            tracing::warn!(%error, "signed in, but the token could not be stored");
        }

        self.clear_flow();
        self.publish(
            app,
            AuthState::Authorized {
                session: AuthSession {
                    login: identity.login,
                    avatar_url: identity.avatar_url,
                    display_name: identity.name,
                    scopes: tokens.scopes,
                },
            },
        );
    }

    /// Abandons an in-flight flow and returns to signed out.
    pub fn cancel(&self, app: &AppHandle) {
        self.cancel_active_flow();
        self.publish(app, AuthState::SignedOut);
    }

    pub fn sign_out(&self, app: &AppHandle) {
        self.cancel_active_flow();
        if let Err(error) = self.store.remove() {
            tracing::warn!(%error, "could not delete the stored token");
        }
        self.publish(app, AuthState::SignedOut);
    }

    /// The stored access token for the configured client id, if any.
    ///
    /// Returns `None` when a token was minted by a different client id, which
    /// keeps the GitHub client from using a token with the wrong reach.
    pub fn access_token(&self) -> Result<Option<String>, AppError> {
        let Some(token) = self.store.load()? else {
            return Ok(None);
        };
        if super::configured_client_id().as_deref() != Some(token.client_id.as_str()) {
            return Ok(None);
        }
        Ok(Some(token.access_token))
    }

    /// Restores a stored session at startup, or validates an explicit refresh.
    pub async fn refresh(self: &Arc<Self>, app: &AppHandle) {
        let Some(client_id) = super::configured_client_id() else {
            self.publish(app, AuthState::SignedOut);
            return;
        };

        let stored = match self.store.load() {
            Ok(token) => token,
            Err(error) => {
                tracing::warn!(%error, "could not read the stored token");
                self.publish(app, AuthState::SignedOut);
                return;
            }
        };

        let Some(stored) = stored else {
            self.publish(app, AuthState::SignedOut);
            return;
        };

        if stored.client_id != client_id {
            tracing::warn!("the stored token was minted by a different client id; discarding it");
            if let Err(error) = self.store.remove() {
                tracing::warn!(%error, "could not discard the stale token");
            }
            self.publish(app, AuthState::SignedOut);
            return;
        }

        match github::fetch_identity(&stored.access_token).await {
            Ok(identity) => {
                self.publish(
                    app,
                    AuthState::Authorized {
                        session: AuthSession {
                            login: identity.login,
                            avatar_url: identity.avatar_url,
                            display_name: identity.name,
                            scopes: stored.scopes,
                        },
                    },
                );
            }
            Err(AppError::TokenRevoked | AppError::AuthDenied) => {
                tracing::warn!("the stored token is no longer valid; signing out");
                if let Err(error) = self.store.remove() {
                    tracing::warn!(%error, "could not discard the revoked token");
                }
                self.publish(app, AuthState::SignedOut);
            }
            Err(error) => {
                // A transient network failure must not throw away a working
                // sign-in; keep the session we already know about.
                if stored.login.is_empty() {
                    self.publish(app, AuthState::failed(&error));
                } else {
                    self.publish(
                        app,
                        AuthState::Authorized {
                            session: AuthSession {
                                login: stored.login,
                                avatar_url: stored.avatar_url,
                                display_name: stored.display_name,
                                scopes: stored.scopes,
                            },
                        },
                    );
                }
            }
        }
    }

    fn cancel_active_flow(&self) {
        if let Some(flow) = self.flow_mutex().take() {
            flow.cancel.cancel();
        }
    }

    fn clear_flow(&self) {
        *self.flow_mutex() = None;
    }
}
