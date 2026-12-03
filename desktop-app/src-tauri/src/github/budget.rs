//! Rate-limit headers, recorded on every response.
//!
//! The client surfaces the snapshot so the UI can show how much budget is left;
//! the scheduler in M7 uses it to back off before GitHub has to say no.

use std::sync::Mutex;

use chrono::{DateTime, TimeZone, Utc};
use reqwest::header::HeaderMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RateLimit {
    pub limit: u32,
    pub remaining: u32,
    pub used: u32,
    pub reset_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Default)]
pub struct RateBudget {
    state: Mutex<Option<RateLimit>>,
}

impl RateBudget {
    pub fn record(&self, headers: &HeaderMap) {
        let limit = parse_u32(headers, "x-ratelimit-limit");
        let remaining = parse_u32(headers, "x-ratelimit-remaining");
        if limit.is_none() && remaining.is_none() {
            return;
        }

        let snapshot = RateLimit {
            limit: limit.unwrap_or_default(),
            remaining: remaining.unwrap_or_default(),
            used: parse_u32(headers, "x-ratelimit-used").unwrap_or_default(),
            reset_at: parse_u32(headers, "x-ratelimit-reset")
                .and_then(|seconds| Utc.timestamp_opt(i64::from(seconds), 0).single()),
        };

        if let Ok(mut state) = self.state.lock() {
            *state = Some(snapshot);
        }
    }

    #[must_use]
    pub fn snapshot(&self) -> Option<RateLimit> {
        self.state.lock().ok().and_then(|state| state.clone())
    }
}

fn parse_u32(headers: &HeaderMap, name: &str) -> Option<u32> {
    headers.get(name)?.to_str().ok()?.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use reqwest::header::HeaderValue;

    #[test]
    fn records_the_rate_limit_headers() {
        let mut headers = HeaderMap::new();
        headers.insert("x-ratelimit-limit", HeaderValue::from_static("5000"));
        headers.insert("x-ratelimit-remaining", HeaderValue::from_static("4990"));
        headers.insert("x-ratelimit-used", HeaderValue::from_static("10"));
        headers.insert("x-ratelimit-reset", HeaderValue::from_static("1767225600"));

        let budget = RateBudget::default();
        budget.record(&headers);

        let snapshot = budget.snapshot().expect("snapshot");
        assert_eq!(snapshot.limit, 5000);
        assert_eq!(snapshot.remaining, 4990);
        assert_eq!(snapshot.used, 10);
        assert!(snapshot.reset_at.is_some());
    }

    #[test]
    fn ignores_headers_without_rate_limit_data() {
        let budget = RateBudget::default();
        budget.record(&HeaderMap::new());
        assert!(budget.snapshot().is_none());
    }
}
