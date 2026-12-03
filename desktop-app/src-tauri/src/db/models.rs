//! Row types. Plain data; the DAOs own the SQL.

/// A GitHub repository known to the app.
#[derive(Debug, Clone)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "a repository mirrors GitHub's independent boolean flags, not one state"
)]
pub struct Repository {
    pub github_id: i64,
    pub owner: String,
    pub name: String,
    pub full_name: String,
    pub private: bool,
    pub fork: bool,
    pub archived: bool,
    pub default_branch: String,
    pub clone_url: String,
    pub size_kb: i64,
    pub pushed_at: Option<String>,
    pub updated_at: Option<String>,
    /// Whether the user has chosen this repository to be backed up.
    pub selected: bool,
    pub last_error: Option<String>,
}

/// A finished or in-flight backup.
#[derive(Debug, Clone)]
pub struct Backup {
    pub id: i64,
    pub github_id: i64,
    pub destination: String,
    pub status: String,
    pub started_at: String,
    pub finished_at: Option<String>,
    pub bundle_name: Option<String>,
    pub bundle_path: Option<String>,
    pub drive_file_id: Option<String>,
    pub size_bytes: Option<i64>,
    pub sha256: Option<String>,
    pub commit_count: Option<i64>,
    pub error: Option<String>,
}

/// The fields needed to open a new backup row.
#[derive(Debug, Clone)]
pub struct NewBackup {
    pub github_id: i64,
    pub destination: String,
    pub status: String,
    pub started_at: String,
    pub bundle_name: Option<String>,
}

/// The fields a backup is closed with.
#[derive(Debug, Clone)]
pub struct BackupOutcome {
    pub status: String,
    pub finished_at: String,
    pub bundle_path: Option<String>,
    pub size_bytes: Option<i64>,
    pub sha256: Option<String>,
    pub commit_count: Option<i64>,
    pub error: Option<String>,
}
