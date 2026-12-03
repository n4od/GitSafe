//! The GitHub OAuth 2.0 device flow.
//!
//! Kept separate from the orchestration in [`super::service`] so the HTTP shapes
//! and the back-off rules can be read and tested on their own.

use std::time::Duration;

use chrono::{DateTime, Utc};
use serde::Deserialize;

use crate::error::AppError;

const DEVICE_CODE_URL: &str = "https://github.com/login/device/code";
const ACCESS_TOKEN_URL: &str = "https://github.com/login/oauth/access_token";
const DEVICE_GRANT_TYPE: &str = "urn:ietf:params:oauth:grant-type:device_code";
const USER_AGENT: &str = "GitSafe-Desktop";

/// GitHub's documented default polling interval, used when it omits one.
const DEFAULT_INTERVAL_SECS: u64 = 5;

/// GitHub's `slow_down` rule: each time it is returned, the polling interval
/// must grow by five seconds for the rest of the session. It is cumulative.
const SLOW_DOWN_STEP: Duration = Duration::from_secs(5);

/// How many consecutive transport failures to ride out before giving up.
///
/// A device code lives for fifteen minutes; a blip in that window must not throw
/// away the user's progress.
const MAX_CONSECUTIVE_FAILURES: u32 = 5;

#[derive(Debug, Clone)]
pub struct DeviceCodeGrant {
    pub device_code: String,
    pub user_code: String,
    pub verification_uri: String,
    pub expires_at: DateTime<Utc>,
    pub interval: Duration,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TokenResponse {
    pub access_token: String,
    pub scopes: Vec<String>,
}

#[derive(Debug, Clone)]
pub enum PollOutcome {
    /// The user has not approved yet. Keep polling.
    Pending,
    /// We polled too fast; GitHub asks us to back off.
    SlowDown,
    Granted(Box<TokenResponse>),
}

/// Polling interval with its back-off state. Split out so the growth rule can be
/// tested without sleeping for it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PollSchedule {
    interval: Duration,
}

impl PollSchedule {
    #[must_use]
    pub fn new(interval: Duration) -> Self {
        Self { interval }
    }

    #[must_use]
    pub fn interval(&self) -> Duration {
        self.interval
    }

    pub fn slow_down(&mut self) {
        self.interval += SLOW_DOWN_STEP;
    }
}

/// Tracks the retry budget for transient polling failures.
#[derive(Debug, Default)]
pub struct PollRetries {
    consecutive: u32,
}

impl PollRetries {
    /// Records a failure and answers whether to keep polling.
    pub fn record_failure(&mut self) -> bool {
        self.consecutive += 1;
        self.consecutive <= MAX_CONSECUTIVE_FAILURES
    }

    pub fn reset(&mut self) {
        self.consecutive = 0;
    }

    #[must_use]
    pub fn consecutive(&self) -> u32 {
        self.consecutive
    }
}

pub struct DeviceFlowClient {
    http: reqwest::Client,
}

impl DeviceFlowClient {
    pub fn new() -> Result<Self, AppError> {
        let http = reqwest::Client::builder()
            .user_agent(USER_AGENT)
            .timeout(Duration::from_secs(30))
            .build()
            .map_err(|error| AppError::Config(format!("cannot build the HTTP client: {error}")))?;
        Ok(Self { http })
    }

    /// Step 1: ask GitHub for a device code and the code the user must type.
    pub async fn request_device_code(
        &self,
        client_id: &str,
        scopes: &[String],
    ) -> Result<DeviceCodeGrant, AppError> {
        let mut form = vec![("client_id", client_id.to_owned())];
        if !scopes.is_empty() {
            form.push(("scope", scopes.join(" ")));
        }

        let response = self
            .http
            .post(DEVICE_CODE_URL)
            .header(reqwest::header::ACCEPT, "application/json")
            .form(&form)
            .send()
            .await
            .map_err(|error| AppError::network(error, true))?;

        // GitHub answers an unrecognised client id with a plain 404, not an
        // OAuth error body.
        if response.status() == reqwest::StatusCode::NOT_FOUND {
            return Err(AppError::Config(
                "GitHub does not recognise this client id. Check GITSAFE_GITHUB_CLIENT_ID and \
                 that device flow is enabled on the app."
                    .to_owned(),
            ));
        }

        let status = response.status();
        if !status.is_success() {
            return Err(AppError::Internal(format!(
                "GitHub device-code request failed ({status})"
            )));
        }

        let body: DeviceCodeResponse = response.json().await.map_err(transport_error)?;

        Ok(DeviceCodeGrant {
            device_code: body.device_code,
            user_code: body.user_code,
            verification_uri: body.verification_uri,
            expires_at: Utc::now() + chrono::Duration::seconds(body.expires_in.max(0)),
            interval: Duration::from_secs(body.interval.max(1)),
        })
    }

    /// Step 2: poll for the token. Expected to be called repeatedly.
    pub async fn poll_device_code(
        &self,
        client_id: &str,
        device_code: &str,
    ) -> Result<PollOutcome, AppError> {
        let form = [
            ("client_id", client_id.to_owned()),
            ("device_code", device_code.to_owned()),
            ("grant_type", DEVICE_GRANT_TYPE.to_owned()),
        ];

        let response = self
            .http
            .post(ACCESS_TOKEN_URL)
            .header(reqwest::header::ACCEPT, "application/json")
            .form(&form)
            .send()
            .await
            .map_err(|error| AppError::network(error, true))?;

        let status = response.status();
        if !status.is_success() {
            return Err(AppError::Internal(format!(
                "GitHub token request failed ({status})"
            )));
        }

        // GitHub answers expected polling outcomes with HTTP 200 and an `error`
        // field, so the status code carries no signal here.
        let raw: TokenRaw = response.json().await.map_err(transport_error)?;

        match raw.error.as_deref() {
            Some("authorization_pending") => Ok(PollOutcome::Pending),
            Some("slow_down") => Ok(PollOutcome::SlowDown),
            Some("access_denied") => Err(AppError::AuthDenied),
            Some("expired_token") => Err(AppError::AuthExpired),
            Some("incorrect_device_code") => Err(AppError::Config(
                "GitHub rejected the device code. The sign-in has to be restarted.".to_owned(),
            )),
            Some("device_flow_disabled") => Err(AppError::Config(
                "device flow is not enabled for this GitHub app. Turn it on in the app's \
                 settings."
                    .to_owned(),
            )),
            Some("incorrect_client_credentials") => Err(AppError::Config(
                "GitHub does not recognise the configured client id.".to_owned(),
            )),
            Some(other) => Err(AppError::Internal(format!(
                "GitHub returned an unexpected OAuth error: {other}"
            ))),
            None => Ok(PollOutcome::Granted(Box::new(raw.into_tokens()?))),
        }
    }
}

fn transport_error(error: reqwest::Error) -> AppError {
    AppError::network(error, true)
}

#[derive(Debug, Deserialize)]
struct DeviceCodeResponse {
    device_code: String,
    user_code: String,
    verification_uri: String,
    expires_in: i64,
    #[serde(default = "default_interval")]
    interval: u64,
}

const fn default_interval() -> u64 {
    DEFAULT_INTERVAL_SECS
}

#[derive(Debug, Deserialize)]
struct TokenRaw {
    access_token: Option<String>,
    scope: Option<String>,
    error: Option<String>,
}

impl TokenRaw {
    fn into_tokens(self) -> Result<TokenResponse, AppError> {
        let access_token = self.access_token.ok_or_else(|| {
            AppError::Internal("GitHub returned no access token and no error".to_owned())
        })?;

        let scopes = self
            .scope
            .unwrap_or_default()
            .split([',', ' '])
            .filter(|part| !part.is_empty())
            .map(str::to_owned)
            .collect();

        Ok(TokenResponse {
            access_token,
            scopes,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slow_down_grows_the_interval_by_five_seconds_each_time() {
        let mut schedule = PollSchedule::new(Duration::from_secs(5));
        assert_eq!(schedule.interval(), Duration::from_secs(5));

        schedule.slow_down();
        assert_eq!(schedule.interval(), Duration::from_secs(10));

        // Cumulative, not a one-off nudge.
        schedule.slow_down();
        assert_eq!(schedule.interval(), Duration::from_secs(15));
    }

    #[test]
    fn a_few_transport_failures_do_not_abandon_a_valid_code() {
        let mut retries = PollRetries::default();
        for _ in 0..MAX_CONSECUTIVE_FAILURES {
            assert!(retries.record_failure(), "should keep polling");
        }
        assert!(!retries.record_failure(), "the budget is spent");
    }

    #[test]
    fn a_success_resets_the_retry_budget() {
        let mut retries = PollRetries::default();
        for _ in 0..MAX_CONSECUTIVE_FAILURES {
            retries.record_failure();
        }
        retries.reset();
        assert_eq!(retries.consecutive(), 0);
        assert!(retries.record_failure(), "a fresh budget after a success");
    }

    #[test]
    fn token_scopes_are_split_on_commas_and_spaces() {
        let raw = TokenRaw {
            access_token: Some("token".to_owned()),
            scope: Some("repo, read:user".to_owned()),
            error: None,
        };
        let tokens = raw.into_tokens().expect("tokens");
        assert_eq!(tokens.scopes, vec!["repo", "read:user"]);
    }
}
