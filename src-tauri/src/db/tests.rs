//! Database tests. Each runs against a fresh in-memory `SQLite`.

use super::migrate::{migrate, MIGRATIONS};
use super::models::{BackupOutcome, NewBackup, Repository};
use super::{backups, repos, retention, settings, Db};

fn sample_repo(github_id: i64, name: &str) -> Repository {
    Repository {
        github_id,
        owner: "acme".to_owned(),
        name: name.to_owned(),
        full_name: format!("acme/{name}"),
        private: false,
        fork: false,
        archived: false,
        default_branch: "main".to_owned(),
        clone_url: format!("https://github.com/acme/{name}.git"),
        size_kb: 42,
        pushed_at: Some("2026-12-01T00:00:00Z".to_owned()),
        updated_at: Some("2026-12-01T00:00:00Z".to_owned()),
        selected: false,
        last_error: None,
    }
}

fn new_backup(github_id: i64, started_at: &str) -> NewBackup {
    NewBackup {
        github_id,
        destination: "local".to_owned(),
        status: "running".to_owned(),
        started_at: started_at.to_owned(),
        bundle_name: None,
    }
}

#[test]
fn migrations_are_idempotent() {
    let db = Db::open_in_memory().expect("open in memory");
    let mut conn = db.connection().expect("connection");

    // Running again must be a no-op, not a second application.
    migrate(&mut conn).expect("re-run migrations");

    let count: i64 = conn
        .query_row("SELECT COUNT(*) FROM schema_migrations", [], |row| {
            row.get(0)
        })
        .expect("count");
    assert_eq!(count, i64::try_from(MIGRATIONS.len()).expect("len"));
}

#[test]
fn repository_round_trip_and_cascade() {
    let db = Db::open_in_memory().expect("open in memory");
    let conn = db.connection().expect("connection");

    repos::upsert(&conn, &sample_repo(1, "api")).expect("upsert");
    let listed = repos::list(&conn).expect("list");
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].full_name, "acme/api");
    assert!(!listed[0].selected);

    repos::set_selected(&conn, 1, true).expect("select");
    let got = repos::get(&conn, 1).expect("get").expect("some");
    assert!(got.selected);

    let id = backups::start(&conn, &new_backup(1, "2026-12-03T00:00:00Z")).expect("start backup");
    assert!(id > 0);

    // Deleting the repository cascades to its backups.
    repos::remove(&conn, 1).expect("remove");
    assert!(backups::list_for_repo(&conn, 1).expect("list").is_empty());
}

#[test]
fn upsert_preserves_the_selected_choice() {
    let db = Db::open_in_memory().expect("open in memory");
    let conn = db.connection().expect("connection");

    repos::upsert(&conn, &sample_repo(7, "web")).expect("upsert");
    repos::set_selected(&conn, 7, true).expect("select");

    // A later refresh from the API must not clear the choice.
    repos::upsert(&conn, &sample_repo(7, "web")).expect("re-upsert");
    assert!(repos::get(&conn, 7).expect("get").expect("some").selected);
}

#[test]
fn backup_start_and_finish() {
    let db = Db::open_in_memory().expect("open in memory");
    let conn = db.connection().expect("connection");
    repos::upsert(&conn, &sample_repo(2, "web")).expect("upsert");

    let id = backups::start(&conn, &new_backup(2, "2026-12-03T00:00:00Z")).expect("start");
    backups::finish(
        &conn,
        id,
        &BackupOutcome {
            status: "succeeded".to_owned(),
            finished_at: "2026-12-03T00:01:00Z".to_owned(),
            bundle_path: Some("/backups/web.bundle".to_owned()),
            size_bytes: Some(123),
            sha256: Some("abc".to_owned()),
            commit_count: Some(4),
            error: None,
        },
    )
    .expect("finish");

    let latest = backups::latest_for_repo(&conn, 2)
        .expect("latest")
        .expect("some");
    assert_eq!(latest.status, "succeeded");
    assert_eq!(latest.size_bytes, Some(123));
    assert_eq!(latest.sha256.as_deref(), Some("abc"));
}

#[test]
fn settings_round_trip() {
    let db = Db::open_in_memory().expect("open in memory");
    let conn = db.connection().expect("connection");

    assert!(settings::get(&conn, "destination").expect("get").is_none());

    settings::set(&conn, "destination", "C:/backups").expect("set");
    assert_eq!(
        settings::get(&conn, "destination").expect("get"),
        Some("C:/backups".to_owned())
    );

    settings::set(&conn, "destination", "D:/backups").expect("update");
    assert_eq!(settings::all(&conn).expect("all").len(), 1);
    assert_eq!(
        settings::get(&conn, "destination").expect("get"),
        Some("D:/backups".to_owned())
    );
}

#[test]
fn retention_keeps_the_newest_per_repo() {
    let db = Db::open_in_memory().expect("open in memory");
    let conn = db.connection().expect("connection");
    repos::upsert(&conn, &sample_repo(3, "api")).expect("upsert");

    for hour in 0..5 {
        let started = format!("2026-12-03T00:0{hour}:00Z");
        backups::start(&conn, &new_backup(3, &started)).expect("start");
    }

    let deleted = retention::prune_backups(&conn, 2).expect("prune");
    assert_eq!(deleted, 3);

    let remaining = backups::list_for_repo(&conn, 3).expect("list");
    assert_eq!(remaining.len(), 2);
    // Newest first.
    assert_eq!(remaining[0].started_at, "2026-12-03T00:04:00Z");
    assert_eq!(remaining[1].started_at, "2026-12-03T00:03:00Z");
}
