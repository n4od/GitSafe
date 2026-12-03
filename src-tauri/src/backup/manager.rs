//! Per-repository single-flight and a global concurrency cap.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use tokio::sync::{OwnedSemaphorePermit, Semaphore};
use tokio_util::sync::CancellationToken;

use crate::error::AppError;

/// How many backups may run at once. Two keeps a modest machine responsive
/// while still using both a fast network and a fast disk.
const MAX_CONCURRENT: usize = 2;

pub struct BackupManager {
    permits: Arc<Semaphore>,
    active: Mutex<HashMap<i64, CancellationToken>>,
}

impl BackupManager {
    #[must_use]
    pub fn new() -> Self {
        Self {
            permits: Arc::new(Semaphore::new(MAX_CONCURRENT)),
            active: Mutex::new(HashMap::new()),
        }
    }

    /// Claims one repository. Fails when it is already running.
    pub fn begin(&self, github_id: i64) -> Result<CancellationToken, AppError> {
        let mut active = self.active.lock().map_err(|_| poisoned())?;
        if active.contains_key(&github_id) {
            return Err(AppError::AlreadyRunning { github_id });
        }
        let cancel = CancellationToken::new();
        active.insert(github_id, cancel.clone());
        Ok(cancel)
    }

    /// Waits for one of the global slots.
    pub async fn acquire(&self) -> Result<OwnedSemaphorePermit, AppError> {
        Arc::clone(&self.permits)
            .acquire_owned()
            .await
            .map_err(|_| AppError::Internal("the backup semaphore was closed".to_owned()))
    }

    pub fn finish(&self, github_id: i64) {
        if let Ok(mut active) = self.active.lock() {
            active.remove(&github_id);
        }
    }

    /// Signals a running backup; returns whether one was found.
    pub fn cancel(&self, github_id: i64) -> bool {
        if let Ok(active) = self.active.lock() {
            if let Some(token) = active.get(&github_id) {
                token.cancel();
                return true;
            }
        }
        false
    }
}

impl Default for BackupManager {
    fn default() -> Self {
        Self::new()
    }
}

fn poisoned() -> AppError {
    AppError::Internal("the backup manager was poisoned".to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_repository_cannot_start_twice() {
        let manager = BackupManager::new();
        let first = manager.begin(7).expect("first");
        assert!(manager.begin(7).is_err());
        manager.finish(7);
        assert!(manager.begin(7).is_ok());
        drop(first);
    }

    #[test]
    fn cancel_only_signals_a_running_repository() {
        let manager = BackupManager::new();
        assert!(!manager.cancel(9));
        let token = manager.begin(9).expect("begin");
        assert!(manager.cancel(9));
        assert!(token.is_cancelled());
        manager.finish(9);
    }
}
