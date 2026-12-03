//! Bundle file names.
//!
//! `<owner>__<repo>_<timestamp>.bundle`. The owner is part of the name so that
//! `alice/app` and `acme/app` cannot be confused in a directory listing, and a
//! timestamp keeps successive bundles distinct. Every segment is sanitised to a
//! conservative character set, so a name can never escape the destination.

use chrono::{DateTime, Utc};

/// Keeps only characters that are safe on every filesystem `GitSafe` targets.
#[must_use]
pub fn sanitize(segment: &str) -> String {
    segment
        .trim()
        .chars()
        .filter(|character| {
            character.is_ascii_alphanumeric() || matches!(character, '.' | '_' | '-')
        })
        .collect()
}

/// Builds the bundle file name for a repository at a given time.
#[must_use]
pub fn bundle_name(full_name: &str, at: DateTime<Utc>) -> Option<String> {
    let (owner, name) = full_name.split_once('/')?;

    let owner = sanitize(owner.trim_end_matches(".git"));
    let name = sanitize(name.trim_end_matches(".git"));

    if owner.is_empty()
        || name.is_empty()
        || owner == "."
        || owner == ".."
        || name == "."
        || name == ".."
    {
        return None;
    }

    Some(format!(
        "{owner}__{name}_{}.bundle",
        at.format("%Y%m%d_%H%M%S")
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    fn at() -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 12, 3, 14, 30, 5).unwrap()
    }

    #[test]
    fn names_include_the_owner_and_a_timestamp() {
        assert_eq!(
            bundle_name("acme/api", at()).as_deref(),
            Some("acme__api_20261203_143005.bundle")
        );
    }

    #[test]
    fn distinguishes_same_named_repositories() {
        assert_ne!(
            bundle_name("alice/app", at()),
            bundle_name("acme/app", at())
        );
    }

    #[test]
    fn strips_unsafe_characters() {
        assert_eq!(
            bundle_name("ac me/na:me", at()).as_deref(),
            Some("acme__name_20261203_143005.bundle")
        );
    }

    #[test]
    fn rejects_malformed_names() {
        assert!(bundle_name("noslash", at()).is_none());
        assert!(bundle_name("/api", at()).is_none());
        assert!(bundle_name("acme/", at()).is_none());
        assert!(bundle_name("acme/..", at()).is_none());
    }
}
