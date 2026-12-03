//! In-memory `ETag` cache.
//!
//! GitHub answers `If-None-Match` with `304 Not Modified` and no body, so the
//! body has to be kept alongside the tag. The cache lives for the process
//! lifetime; it avoids spending rate limit on unchanged pages, not disk I/O.

use std::collections::HashMap;
use std::sync::Mutex;

#[derive(Debug)]
struct Entry {
    etag: String,
    body: Vec<u8>,
}

#[derive(Debug, Default)]
pub struct EtagCache {
    entries: Mutex<HashMap<String, Entry>>,
}

impl EtagCache {
    #[must_use]
    pub fn etag(&self, url: &str) -> Option<String> {
        self.entries
            .lock()
            .ok()?
            .get(url)
            .map(|entry| entry.etag.clone())
    }

    #[must_use]
    pub fn body(&self, url: &str) -> Option<Vec<u8>> {
        self.entries
            .lock()
            .ok()?
            .get(url)
            .map(|entry| entry.body.clone())
    }

    pub fn put(&self, url: &str, etag: &str, body: &[u8]) {
        if let Ok(mut entries) = self.entries.lock() {
            entries.insert(
                url.to_owned(),
                Entry {
                    etag: etag.to_owned(),
                    body: body.to_vec(),
                },
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stores_and_returns_an_entry() {
        let cache = EtagCache::default();
        assert!(cache.etag("url").is_none());

        cache.put("url", "etag", b"body");

        assert_eq!(cache.etag("url").as_deref(), Some("etag"));
        assert_eq!(cache.body("url").as_deref(), Some(&b"body"[..]));
    }
}
