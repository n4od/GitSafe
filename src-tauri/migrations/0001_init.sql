-- GitSafe Desktop schema, version 1.
--
-- Append-only: a shipped migration has already run on someone's machine, so
-- never edit this file. Corrections go in a new 000N_*.sql file.

CREATE TABLE IF NOT EXISTS meta (
    key   TEXT PRIMARY KEY,
    value TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS accounts (
    login        TEXT PRIMARY KEY,
    github_id    INTEGER,
    avatar_url   TEXT,
    display_name TEXT,
    is_active    INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE IF NOT EXISTS repositories (
    github_id      INTEGER PRIMARY KEY,
    owner          TEXT NOT NULL,
    name           TEXT NOT NULL,
    full_name      TEXT NOT NULL,
    private        INTEGER NOT NULL DEFAULT 0,
    fork           INTEGER NOT NULL DEFAULT 0,
    archived       INTEGER NOT NULL DEFAULT 0,
    default_branch TEXT,
    clone_url      TEXT,
    size_kb        INTEGER,
    pushed_at      TEXT,
    updated_at     TEXT,
    selected       INTEGER NOT NULL DEFAULT 0,
    last_error     TEXT
);

CREATE TABLE IF NOT EXISTS backups (
    id            INTEGER PRIMARY KEY AUTOINCREMENT,
    github_id     INTEGER NOT NULL REFERENCES repositories(github_id) ON DELETE CASCADE,
    destination   TEXT NOT NULL,
    status        TEXT NOT NULL,
    started_at    TEXT NOT NULL,
    finished_at   TEXT,
    bundle_name   TEXT,
    bundle_path   TEXT,
    drive_file_id TEXT,
    size_bytes    INTEGER,
    sha256        TEXT,
    commit_count  INTEGER,
    error         TEXT
);

CREATE INDEX IF NOT EXISTS idx_backups_repo ON backups (github_id, started_at DESC);

CREATE TABLE IF NOT EXISTS settings (
    key   TEXT PRIMARY KEY,
    value TEXT NOT NULL
);
