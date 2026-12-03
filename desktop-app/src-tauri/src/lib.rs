//! `GitSafe` Desktop — local-first GitHub repository backup.
//!
//! The binary is intentionally thin: [`run`] owns the Tauri builder, every
//! other module is a leaf that can be unit-tested without a window. This file
//! is the composition root: it is the only place that knows about all of the
//! subsystems at once.

#![forbid(unsafe_code)]

pub mod commands;
pub mod error;
pub mod logging;
pub mod redact;
pub mod state;

use tauri::Manager;

/// Starts the desktop application and blocks until the window closes.
pub fn run() {
    let result = tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(bootstrap)
        .invoke_handler(tauri::generate_handler![commands::system::system_info])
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
    app.manage(state::AppState::new());

    tracing::info!(
        version = env!("CARGO_PKG_VERSION"),
        target_os = std::env::consts::OS,
        target_arch = std::env::consts::ARCH,
        "gitsafe starting"
    );

    if let Some(window) = app.get_webview_window("main") {
        window.show()?;
        window.set_focus()?;
    }

    Ok(())
}
