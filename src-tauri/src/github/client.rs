//! GitHub REST client: identity and paginated repository discovery.

use std::time::Duration;

use reqwest::header::{HeaderMap, ACCEPT, ETAG, IF_NONE_MATCH};
use reqwest::StatusCode;

use crate::error::AppError;

use super::budget::{RateBudget, RateLimit};
use super::etag::EtagCache;
use super::models::{Identity, Repository, UserResponse};

const ACCEPT_VALUE: &str = "application/vnd.github+json";
const PER_PAGE: u32 = 100;

/// A hard stop for a pagination loop that never terminates. GitHub caps a
/// realistic account far below this.
const MAX_PAGES: u32 = 100;

pub struct GitHubClient {
    http: reqwest::Client,
    base_url: String,
    etags: EtagCache,
    budget: RateBudget,
}

impl GitHubClient {
    pub fn new() -> Result<Self, AppError> {
        let http = reqwest::Client::builder()
            .user_agent(super::endpoints::USER_AGENT)
            .timeout(Duration::from_secs(30))
            .build()
            .map_err(|error| AppError::Config(format!("cannot build the HTTP client: {error}")))?;

        Ok(Self {
            http,
            base_url: super::endpoints::api_base(),
            etags: EtagCache::default(),
            budget: RateBudget::default(),
        })
    }

    #[must_use]
    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    /// The most recent rate-limit snapshot, if any response carried one.
    #[must_use]
    pub fn rate_limit(&self) -> Option<RateLimit> {
        self.budget.snapshot()
    }

    /// `GET /user` — who the token belongs to, and whether it still works.
    pub async fn fetch_identity(&self, access_token: &str) -> Result<Identity, AppError> {
        let url = format!("{}/user", self.base_url);
        let response = self.send(access_token, &url, false).await?;
        let status = response.status();
        let headers = response.headers().clone();

        if !status.is_success() {
            let body = response.text().await.unwrap_or_default();
            return Err(map_http_error(status, &headers, &body));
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

    /// Every repository the token can reach, walking every page.
    pub async fn list_repositories(&self, access_token: &str) -> Result<Vec<Repository>, AppError> {
        let mut repositories = Vec::new();
        let mut next = Some(self.repositories_url(1));
        let mut pages = 0_u32;

        while let Some(url) = next {
            pages += 1;
            if pages > MAX_PAGES {
                tracing::warn!(pages, "stopping repository pagination after the page cap");
                break;
            }

            let (body, link) = self.get_page(access_token, &url).await?;
            let page: Vec<Repository> = serde_json::from_slice(&body).map_err(|error| {
                AppError::Internal(format!("cannot parse repositories: {error}"))
            })?;
            repositories.extend(page);
            next = next_link(link.as_deref());
        }

        Ok(repositories)
    }

    fn repositories_url(&self, page: u32) -> String {
        format!(
            "{}/user/repos?affiliation=owner,collaborator,organization_member&per_page={PER_PAGE}&page={page}",
            self.base_url
        )
    }

    async fn send(
        &self,
        access_token: &str,
        url: &str,
        cache: bool,
    ) -> Result<reqwest::Response, AppError> {
        let mut request = self
            .http
            .get(url)
            .header(ACCEPT, ACCEPT_VALUE)
            .header("X-GitHub-Api-Version", super::endpoints::API_VERSION)
            .bearer_auth(access_token);

        if cache {
            if let Some(etag) = self.etags.etag(url) {
                request = request.header(IF_NONE_MATCH, etag);
            }
        }

        let response = request
            .send()
            .await
            .map_err(|error| AppError::network(error, true))?;
        self.budget.record(response.headers());
        Ok(response)
    }

    async fn get_page(
        &self,
        access_token: &str,
        url: &str,
    ) -> Result<(Vec<u8>, Option<String>), AppError> {
        let response = self.send(access_token, url, true).await?;
        let status = response.status();
        let headers = response.headers().clone();
        let link = headers
            .get("link")
            .and_then(|value| value.to_str().ok())
            .map(str::to_owned);

        if status == StatusCode::NOT_MODIFIED {
            let body = self.etags.body(url).ok_or_else(|| {
                AppError::Internal("GitHub returned 304 with no cached body".to_owned())
            })?;
            return Ok((body, link));
        }

        if !status.is_success() {
            let body = response.text().await.unwrap_or_default();
            return Err(map_http_error(status, &headers, &body));
        }

        let body = response
            .bytes()
            .await
            .map_err(|error| AppError::network(error, true))?
            .to_vec();

        if let Some(etag) = headers.get(ETAG).and_then(|value| value.to_str().ok()) {
            self.etags.put(url, etag, &body);
        }

        Ok((body, link))
    }
}

/// Extracts the `rel="next"` target from a GitHub `Link` header.
fn next_link(header: Option<&str>) -> Option<String> {
    for part in header?.split(',') {
        let mut segments = part.split(';');
        let Some(first) = segments.next() else {
            continue;
        };
        let target = first
            .trim()
            .trim_start_matches('<')
            .trim_end_matches('>')
            .to_owned();
        if target.is_empty() {
            continue;
        }
        let is_next = segments.any(|segment| {
            let segment = segment.trim();
            segment == "rel=\"next\"" || segment == "rel=next"
        });
        if is_next {
            return Some(target);
        }
    }
    None
}

/// Turns an unsuccessful GitHub response into the user-facing error contract.
fn map_http_error(status: StatusCode, headers: &HeaderMap, body: &str) -> AppError {
    let lower = body.to_lowercase();
    let is_secondary = headers.contains_key("retry-after")
        || lower.contains("secondary rate limit")
        || lower.contains("abuse detection");

    if is_secondary {
        let retry_after = headers
            .get("retry-after")
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.parse::<u64>().ok())
            .map_or(Duration::from_secs(60), Duration::from_secs);
        return AppError::SecondaryRateLimited { retry_after };
    }

    match status {
        StatusCode::UNAUTHORIZED => AppError::TokenRevoked,
        StatusCode::FORBIDDEN => {
            if let Some(sso) = headers.get("x-github-sso") {
                tracing::warn!(
                    sso = sso.to_str().unwrap_or_default(),
                    "GitHub requires SAML SSO authorization"
                );
                return AppError::SamlSsoRequired;
            }

            if headers
                .get("x-ratelimit-remaining")
                .and_then(|value| value.to_str().ok())
                == Some("0")
            {
                let reset_at = headers
                    .get("x-ratelimit-reset")
                    .and_then(|value| value.to_str().ok())
                    .and_then(|value| value.parse::<i64>().ok())
                    .and_then(|seconds| chrono::DateTime::from_timestamp(seconds, 0))
                    .unwrap_or_else(|| chrono::Utc::now() + chrono::Duration::seconds(60));
                return AppError::RateLimited { reset_at };
            }

            AppError::Forbidden { scope: None }
        }
        StatusCode::NOT_FOUND => AppError::NotFound,
        _ => AppError::Internal(format!("GitHub API returned {status}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use reqwest::header::HeaderValue;

    fn headers(entries: &[(&'static str, &'static str)]) -> HeaderMap {
        let mut map = HeaderMap::new();
        for (name, value) in entries {
            map.insert(*name, HeaderValue::from_static(value));
        }
        map
    }

    #[test]
    fn next_link_finds_the_following_page() {
        let header = r#"<https://api.github.com/user/repos?page=2>; rel="next", <https://api.github.com/user/repos?page=5>; rel="last""#;
        assert_eq!(
            next_link(Some(header)).as_deref(),
            Some("https://api.github.com/user/repos?page=2")
        );
        assert!(next_link(None).is_none());
        assert!(next_link(Some(r#"<https://x>; rel="last""#)).is_none());
    }

    #[test]
    fn unauthorized_maps_to_token_revoked() {
        let error = map_http_error(StatusCode::UNAUTHORIZED, &HeaderMap::new(), "");
        assert_eq!(error.code(), "token_revoked");
    }

    #[test]
    fn primary_rate_limit_maps_to_reset_time() {
        let error = map_http_error(
            StatusCode::FORBIDDEN,
            &headers(&[
                ("x-ratelimit-remaining", "0"),
                ("x-ratelimit-reset", "1767225600"),
            ]),
            "",
        );
        assert_eq!(error.code(), "rate_limited");
    }

    #[test]
    fn saml_403_gets_its_own_code() {
        let error = map_http_error(
            StatusCode::FORBIDDEN,
            &headers(&[(
                "x-github-sso",
                "required; url=https://github.com/orgs/acme/sso",
            )]),
            "",
        );
        assert_eq!(error.code(), "saml_sso");
    }

    #[test]
    fn secondary_rate_limit_prefers_retry_after() {
        let error = map_http_error(
            StatusCode::FORBIDDEN,
            &headers(&[("retry-after", "42")]),
            "You have exceeded a secondary rate limit",
        );
        assert_eq!(error.code(), "secondary_rate_limited");
    }

    #[test]
    fn not_found_maps_to_not_found() {
        let error = map_http_error(StatusCode::NOT_FOUND, &HeaderMap::new(), "");
        assert_eq!(error.code(), "not_found");
    }
}
