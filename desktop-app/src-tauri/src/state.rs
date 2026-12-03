//! Shared process state.
//!
//! For now this only carries the shutdown flag; later milestones attach the
//! database handle, auth service and backup queue here.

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
