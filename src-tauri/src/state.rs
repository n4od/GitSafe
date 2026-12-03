//! Shared process state.

use std::sync::atomic::{AtomicBool, Ordering};

/// State shared across the process, managed by Tauri.
#[derive(Debug, Default)]
pub struct AppState {
    shutting_down: AtomicBool,
}

impl AppState {
    /// Creates the shared state.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            shutting_down: AtomicBool::new(false),
        }
    }

    /// Whether the app has begun shutting down.
    #[must_use]
    pub fn is_shutting_down(&self) -> bool {
        self.shutting_down.load(Ordering::Relaxed)
    }
}

/// Preferences that a synchronous event handler (the window close button) needs
/// to read without touching the database.
#[derive(Debug)]
pub struct ShellState {
    /// Hide to the tray instead of quitting when the window is closed.
    pub close_to_tray: AtomicBool,
    /// Set just before the tray's Quit, so the close handler lets it through.
    pub quitting: AtomicBool,
}

impl ShellState {
    #[must_use]
    pub fn new(close_to_tray: bool) -> Self {
        Self {
            close_to_tray: AtomicBool::new(close_to_tray),
            quitting: AtomicBool::new(false),
        }
    }
}
