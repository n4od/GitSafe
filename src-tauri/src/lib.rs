//! `GitSafe` Desktop — local-first GitHub repository backup.
//!
//! The binary is intentionally thin: [`run`] owns the Tauri builder, every
//! other module is a leaf that can be unit-tested without a window. This file
//! is the composition root: it is the only place that knows about all of the
//! subsystems at once.

#![forbid(unsafe_code)]

pub mod auth;
pub mod backup;
pub mod commands;
pub mod db;
pub mod error;
pub mod github;
pub mod logging;
pub mod paths;
pub mod redact;
pub mod state;

use std::sync::Arc;

use tauri::Manager;

use crate::auth::TokenStore;

/// Starts the desktop application and blocks until the window closes.
pub fn run() {
    let result = tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .setup(bootstrap)
        .invoke_handler(tauri::generate_handler![
            commands::auth::auth_get_snapshot,
            commands::auth::auth_start,
            commands::auth::auth_cancel,
            commands::auth::auth_sign_out,
            commands::auth::auth_refresh,
            commands::backup::backup_all,
            commands::backup::backup_cancel,
            commands::backup::backup_history,
            commands::backup::backup_start,
            commands::repos::repos_available,
            commands::repos::repos_list,
            commands::repos::repos_refresh,
            commands::repos::repos_set_selected,
            commands::settings::settings_destination,
            commands::settings::settings_set_destination,
            commands::system::system_info,
            commands::system::system_reveal,
        ])
        .run(tauri::generate_context!());

    if let Err(error) = result {
        // The tracing subscriber may not exist yet if setup failed early.
        eprintln!("fatal: failed to start GitSafe: {error}");
        std::process::exit(1);
    }
}

/// Wires the process together and shows the window.
fn bootstrap(app: &mut tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    logging::init(app.handle())?;

    // Durable local state: settings, the repository cache and backup history.
    let data_directory = app.path().app_data_dir()?;
    std::fs::create_dir_all(&data_directory)?;
    let database_path = data_directory.join("gitsafe.db");
    let database = db::Db::open(&database_path)?;
    app.manage(database.clone());
    tracing::info!(database = %database_path.display(), "database ready");

    // Token custody: the OS keychain, or session-only memory when it is not
    // available. Nothing is ever written to disk in the fallback.
    let keyring = auth::KeyringStore::new();
    let token_store: Arc<dyn auth::TokenStore> = match keyring.probe() {
        Ok(()) => Arc::new(keyring),
        Err(error) => {
            tracing::warn!(
                %error,
                "the OS keychain is unavailable; sign-in will not persist beyond this session"
            );
            Arc::new(auth::MemoryStore::new())
        }
    };

    if auth::configured_client_id().is_none() {
        tracing::warn!("GITSAFE_GITHUB_CLIENT_ID is not set; GitHub sign-in is disabled");
    }

    let auth_service = Arc::new(auth::AuthService::new(token_store));
    app.manage(Arc::clone(&auth_service));
    app.manage(state::AppState::new());

    // The GitHub client owns the HTTP connection, ETag cache and rate budget.
    app.manage(github::GitHubClient::new()?);

    // Backups shell out to git; a missing or old git is reported at startup and
    // again with a clear error when a backup is attempted.
    match backup::git::check() {
        Ok(availability) => tracing::info!(git = %availability.version, "git is available"),
        Err(error) => {
            tracing::warn!(%error, "git is unavailable; backups will fail until it is installed");
        }
    }
    app.manage(Arc::new(backup::BackupManager::new()));

    tracing::info!(
        version = env!("CARGO_PKG_VERSION"),
        target_os = std::env::consts::OS,
        target_arch = std::env::consts::ARCH,
        client_id_configured = auth::configured_client_id().is_some(),
        scopes = %auth::configured_scopes().join(" "),
        "gitsafe starting"
    );

    if let Some(window) = app.get_webview_window("main") {
        window.show()?;
        window.set_focus()?;
    }

    // Restore a stored sign-in without blocking first paint. The window asks
    // for the snapshot on mount, so it cannot miss the result.
    let handle = app.handle().clone();
    tauri::async_runtime::spawn(async move {
        auth_service.refresh(&handle).await;
    });

    // Retention touches potentially many rows, so it runs after the window is
    // up rather than delaying first paint.
    let sweep_db = database.clone();
    tauri::async_runtime::spawn(async move {
        match sweep_db
            .with_connection(|conn| {
                db::retention::prune_backups(conn, db::retention::DEFAULT_BACKUP_RETENTION)
            })
            .await
        {
            Ok(deleted) => tracing::info!(deleted, "backup retention sweep complete"),
            Err(error) => tracing::warn!(%error, "backup retention sweep failed"),
        }
    });

    Ok(())
}
