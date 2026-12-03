//! Producing a restorable `git bundle`.
//!
//! The token reaches `git` only through `http.extraheader` environment config,
//! never in argv or a URL, and every command's output is redacted.

pub mod engine;
pub mod git;
pub mod hash;
pub mod manager;
pub mod naming;

pub use engine::{run_backup, BackupArtifact, BackupRequest};
pub use manager::BackupManager;
