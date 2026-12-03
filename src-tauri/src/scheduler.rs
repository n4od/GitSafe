//! In-app scheduler.
//!
//! While the app is running, a background task checks once a minute whether a
//! scheduled backup is due. Scheduled runs skip repositories backed up in the
//! last 20 hours or with no new pushes, mirroring the server's daily job.

use std::time::{Duration, Instant};

use tauri::{AppHandle, Manager};

use crate::commands::backup;
use crate::db::Db;
use crate::settings::Settings;

/// How often the scheduler wakes to check whether a run is due.
const TICK: Duration = Duration::from_secs(60);

pub fn spawn(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        let mut last_run: Option<Instant> = None;

        loop {
            let settings = load(&app);

            let run_now = if last_run.is_none() && settings.backup_on_launch {
                true
            } else if settings.schedule_enabled {
                last_run.is_none_or(|last| last.elapsed() >= interval(&settings))
            } else {
                false
            };

            if run_now {
                match backup::run_all_from_app(&app, true) {
                    Ok(count) if count > 0 => tracing::info!(count, "scheduled backups queued"),
                    Ok(_) => {}
                    Err(error) => tracing::warn!(%error, "scheduled backup run failed"),
                }
                last_run = Some(Instant::now());
            }

            tokio::time::sleep(TICK).await;
        }
    });
}

fn interval(settings: &Settings) -> Duration {
    let hours = u64::from(settings.schedule_interval_hours.max(1));
    Duration::from_secs(hours * 60 * 60)
}

fn load(app: &AppHandle) -> Settings {
    app.try_state::<Db>()
        .and_then(|db| Settings::load(&db).ok())
        .unwrap_or_default()
}

/// Exposed for tests: whether a scheduled run should start now.
#[must_use]
pub fn is_due(last_run: Option<Instant>, settings: &Settings, now: Instant) -> bool {
    if last_run.is_none() && settings.backup_on_launch {
        return true;
    }
    if !settings.schedule_enabled {
        return false;
    }
    last_run.is_none_or(|last| now.duration_since(last) >= interval(settings))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn launch_backup_fires_once() {
        let settings = Settings {
            backup_on_launch: true,
            ..Settings::default()
        };
        let now = Instant::now();
        assert!(is_due(None, &settings, now));
        assert!(!is_due(Some(now), &settings, now));
    }

    #[test]
    fn interval_schedule_waits_for_the_interval() {
        let settings = Settings {
            schedule_enabled: true,
            schedule_interval_hours: 6,
            ..Settings::default()
        };
        let now = Instant::now();
        assert!(is_due(None, &settings, now));
        assert!(!is_due(
            Some(now),
            &settings,
            now + Duration::from_secs(3600)
        ));
        assert!(is_due(
            Some(now),
            &settings,
            now + Duration::from_secs(7 * 3600)
        ));
    }

    #[test]
    fn nothing_is_due_when_everything_is_off() {
        let settings = Settings::default();
        assert!(!is_due(None, &settings, Instant::now()));
    }
}
