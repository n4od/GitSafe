//! `git` discovery and execution.

use std::path::Path;
use std::process::{Command, Stdio};
use std::time::Duration;

use base64::Engine as _;
use tokio_util::sync::CancellationToken;

use crate::error::AppError;
use crate::redact;

/// The minimum version that supports `http.extraheader` from the environment.
pub const MIN_VERSION: (u32, u32) = (2, 31);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitAvailability {
    pub version: String,
    pub version_tuple: (u32, u32),
}

/// Checks that `git` is installed and recent enough.
pub fn check() -> Result<GitAvailability, AppError> {
    let output = Command::new("git")
        .arg("--version")
        .stdin(Stdio::null())
        .output()
        .map_err(|error| AppError::Git(format!("git was not found on PATH: {error}")))?;

    if !output.status.success() {
        return Err(AppError::Git("git --version failed".to_owned()));
    }

    let version = String::from_utf8_lossy(&output.stdout).trim().to_owned();
    let parsed = parse_version(&version)
        .ok_or_else(|| AppError::Git(format!("unexpected git version: {version}")))?;

    if parsed < MIN_VERSION {
        return Err(AppError::Git(format!(
            "git {}.{} is too old; GitSafe needs {}.{} or newer",
            parsed.0, parsed.1, MIN_VERSION.0, MIN_VERSION.1
        )));
    }

    Ok(GitAvailability {
        version,
        version_tuple: parsed,
    })
}

fn parse_version(output: &str) -> Option<(u32, u32)> {
    let rest = output.strip_prefix("git version ")?;
    let mut parts = rest.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next()?.parse().ok()?;
    Some((major, minor))
}

/// Clones `clone_url` as a mirror into `mirror_path`.
pub fn mirror_clone(
    clone_url: &str,
    token: &str,
    mirror_path: &Path,
    home: &Path,
    cancel: &CancellationToken,
) -> Result<(), AppError> {
    let mirror = mirror_path.to_string_lossy().into_owned();
    run_git(
        &["clone", "--mirror", clone_url, &mirror],
        token,
        home,
        cancel,
        "clone",
    )
    .map(|_| ())
}

/// Writes a bundle of every ref and returns the commit count.
pub fn create_bundle(
    mirror_path: &Path,
    bundle_path: &Path,
    token: &str,
    home: &Path,
    cancel: &CancellationToken,
) -> Result<u64, AppError> {
    let mirror = mirror_path.to_string_lossy().into_owned();
    let bundle = bundle_path.to_string_lossy().into_owned();

    run_git(
        &["-C", &mirror, "bundle", "create", &bundle, "--all"],
        token,
        home,
        cancel,
        "bundle",
    )?;

    let count = run_git(
        &["-C", &mirror, "rev-list", "--all", "--count"],
        token,
        home,
        cancel,
        "rev-list",
    )?;

    Ok(count.trim().parse().unwrap_or(0))
}

fn run_git(
    args: &[&str],
    token: &str,
    home: &Path,
    cancel: &CancellationToken,
    context: &str,
) -> Result<String, AppError> {
    let log_path = home.join(format!("git-{context}.log"));
    let log = std::fs::File::create(&log_path)
        .map_err(|error| AppError::Git(format!("cannot create the git log: {error}")))?;
    let stderr = log
        .try_clone()
        .map_err(|error| AppError::Git(format!("cannot clone the git log handle: {error}")))?;

    let mut command = Command::new("git");
    command
        .args(args)
        .envs(environment(token, home))
        .stdout(Stdio::from(log))
        .stderr(Stdio::from(stderr));

    let mut child = command
        .spawn()
        .map_err(|error| AppError::Git(format!("cannot run git: {error}")))?;

    loop {
        if cancel.is_cancelled() {
            let _ = child.kill();
            let _ = child.wait();
            return Err(AppError::Cancelled);
        }

        match child.try_wait() {
            Ok(Some(status)) => {
                let output = std::fs::read_to_string(&log_path).unwrap_or_default();
                if status.success() {
                    return Ok(output);
                }
                if output
                    .to_lowercase()
                    .contains("refusing to create empty bundle")
                {
                    return Err(AppError::EmptyRepository);
                }
                return Err(AppError::Git(format!(
                    "{context} failed: {}",
                    redact::redact(output.trim())
                )));
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(100)),
            Err(error) => {
                return Err(AppError::Git(format!("cannot wait for git: {error}")));
            }
        }
    }
}

/// The environment passed to git: the token only in an extraheader, no host
/// config, and no interactive prompt.
#[must_use]
pub fn environment(token: &str, home: &Path) -> Vec<(String, String)> {
    let auth = format!(
        "Authorization: Basic {}",
        base64::engine::general_purpose::STANDARD.encode(format!("x-access-token:{token}"))
    );

    vec![
        ("GIT_ALLOW_PROTOCOL".to_owned(), "https".to_owned()),
        ("GIT_TERMINAL_PROMPT".to_owned(), "0".to_owned()),
        ("GIT_CONFIG_NOSYSTEM".to_owned(), "1".to_owned()),
        (
            "GIT_CONFIG_GLOBAL".to_owned(),
            home.join("gitconfig-none").to_string_lossy().into_owned(),
        ),
        ("GIT_CONFIG_COUNT".to_owned(), "1".to_owned()),
        (
            "GIT_CONFIG_KEY_0".to_owned(),
            "http.https://github.com/.extraheader".to_owned(),
        ),
        ("GIT_CONFIG_VALUE_0".to_owned(), auth),
        ("HOME".to_owned(), home.to_string_lossy().into_owned()),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_version_strings() {
        assert_eq!(parse_version("git version 2.45.1.windows.1"), Some((2, 45)));
        assert_eq!(parse_version("git version 2.31.0"), Some((2, 31)));
        assert_eq!(parse_version("nonsense"), None);
    }

    #[test]
    fn token_is_only_in_the_extraheader() {
        let home = Path::new("C:/tmp/job");
        let vars: std::collections::HashMap<_, _> =
            environment("secret", home).into_iter().collect();

        assert_eq!(
            vars.get("GIT_CONFIG_KEY_0").map(String::as_str),
            Some("http.https://github.com/.extraheader")
        );
        let value = vars.get("GIT_CONFIG_VALUE_0").expect("header");
        assert!(value.starts_with("Authorization: Basic "));
        assert!(!value.contains("secret"));
        assert!(vars.values().all(|value| value != "secret"));
    }

    use std::path::PathBuf;
    use std::process::Command;
    use tempfile::TempDir;

    fn run_git(args: &[&str], cwd: &Path) {
        let status = Command::new("git")
            .args(args)
            .current_dir(cwd)
            .status()
            .expect("git is installed");
        assert!(status.success(), "git {args:?} failed");
    }

    fn commit(origin: &Path) {
        std::fs::write(origin.join("README.md"), "hello").expect("write");
        run_git(
            &[
                "-c",
                "user.email=test@example.com",
                "-c",
                "user.name=Test",
                "add",
                ".",
            ],
            origin,
        );
        run_git(
            &[
                "-c",
                "user.email=test@example.com",
                "-c",
                "user.name=Test",
                "commit",
                "-q",
                "-m",
                "init",
            ],
            origin,
        );
    }

    fn home_dir(workspace: &Path) -> PathBuf {
        let home = workspace.join("home");
        std::fs::create_dir_all(&home).expect("home");
        home
    }

    #[test]
    fn bundles_a_mirror_and_counts_commits() {
        let workspace = TempDir::new().expect("temp");
        let origin = workspace.path().join("origin");
        std::fs::create_dir_all(&origin).expect("origin");
        run_git(&["init", "-q", "-b", "main"], &origin);
        commit(&origin);

        let mirror = workspace.path().join("mirror.git");
        run_git(
            &[
                "clone",
                "--mirror",
                origin.to_str().unwrap(),
                mirror.to_str().unwrap(),
            ],
            workspace.path(),
        );

        let bundle = workspace.path().join("out.bundle");
        let cancel = CancellationToken::new();
        let count = create_bundle(
            &mirror,
            &bundle,
            "token",
            &home_dir(workspace.path()),
            &cancel,
        )
        .expect("bundle");

        assert_eq!(count, 1);
        assert!(bundle.exists());
    }

    #[test]
    fn an_empty_repository_is_reported_distinctly() {
        let workspace = TempDir::new().expect("temp");
        let mirror = workspace.path().join("empty.git");
        run_git(
            &["init", "--bare", "-q", mirror.to_str().unwrap()],
            workspace.path(),
        );

        let bundle = workspace.path().join("empty.bundle");
        let cancel = CancellationToken::new();
        let error = create_bundle(
            &mirror,
            &bundle,
            "token",
            &home_dir(workspace.path()),
            &cancel,
        )
        .expect_err("empty repositories cannot be bundled");

        assert_eq!(error.code(), "empty_repository");
    }
}
