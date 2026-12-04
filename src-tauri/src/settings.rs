//! Application settings, stored as typed keys in the `settings` table.
//!
//! The keys are the schema: a [`Settings`] struct round-trips through plain text
//! so a new field needs a loader and a save line, never a migration.

use serde::Serialize;
use ts_rs::TS;

use crate::db::Db;
use crate::error::AppError;

/// Settings the app persists. Booleans and numbers are stored as text.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[allow(
    clippy::struct_excessive_bools,
    reason = "settings are independent flags, not one state"
)]
pub struct Settings {
    /// Where bundles are written. Empty means the default (`Downloads/GitSafe`).
    pub destination: String,
    /// Whether the app backs up on a timer while it is running.
    pub schedule_enabled: bool,
    /// Hours between scheduled runs.
    pub schedule_interval_hours: u32,
    /// Whether the app backs up once shortly after launch.
    pub backup_on_launch: bool,
    /// Whether a finished backup raises an OS notification.
    pub notifications_enabled: bool,
    /// Quiet hours, inclusive of `from` and exclusive of `to` (0–23, local time).
    pub quiet_hours_from: u32,
    pub quiet_hours_to: u32,
    /// How many backup records to keep per repository.
    pub retention_per_repo: u32,
    /// Keep the app in the tray when the window is closed.
    pub close_to_tray: bool,
    /// Start the app when the user signs in to the OS.
    pub autostart: bool,
    /// Check for a newer release once at launch.
    pub check_updates_on_launch: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            destination: String::new(),
            schedule_enabled: false,
            schedule_interval_hours: 6,
            backup_on_launch: false,
            notifications_enabled: true,
            quiet_hours_from: 22,
            quiet_hours_to: 7,
            retention_per_repo: 10,
            close_to_tray: true,
            autostart: false,
            check_updates_on_launch: true,
        }
    }
}

/// Every persisted key, in the order they are written.
const KEYS: &[&str] = &[
    "destination",
    "schedule_enabled",
    "schedule_interval_hours",
    "backup_on_launch",
    "notifications_enabled",
    "quiet_hours_from",
    "quiet_hours_to",
    "retention_per_repo",
    "close_to_tray",
    "autostart",
    "check_updates_on_launch",
];

impl Settings {
    /// Loads every setting, falling back to the default for any missing key.
    pub fn load(database: &Db) -> Result<Self, AppError> {
        let conn = database.connection()?;
        let mut settings = Self::default();
        let raw = |key: &str| crate::db::settings::get(&conn, key).ok().flatten();

        if let Some(value) = raw("destination") {
            settings.destination = value;
        }
        settings.schedule_enabled = parse_bool(raw("schedule_enabled"), settings.schedule_enabled);
        settings.schedule_interval_hours = parse_u32(
            raw("schedule_interval_hours"),
            settings.schedule_interval_hours,
        );
        settings.backup_on_launch = parse_bool(raw("backup_on_launch"), settings.backup_on_launch);
        settings.notifications_enabled =
            parse_bool(raw("notifications_enabled"), settings.notifications_enabled);
        settings.quiet_hours_from = parse_u32(raw("quiet_hours_from"), settings.quiet_hours_from);
        settings.quiet_hours_to = parse_u32(raw("quiet_hours_to"), settings.quiet_hours_to);
        settings.retention_per_repo =
            parse_u32(raw("retention_per_repo"), settings.retention_per_repo);
        settings.close_to_tray = parse_bool(raw("close_to_tray"), settings.close_to_tray);
        settings.autostart = parse_bool(raw("autostart"), settings.autostart);
        settings.check_updates_on_launch = parse_bool(
            raw("check_updates_on_launch"),
            settings.check_updates_on_launch,
        );

        Ok(settings)
    }

    /// Clamps every field to a sane range and persists it.
    pub fn save(&self, database: &Db) -> Result<(), AppError> {
        let conn = database.connection()?;
        let values: [String; 11] = [
            self.destination.clone(),
            self.schedule_enabled.to_string(),
            self.schedule_interval_hours.clamp(1, 168).to_string(),
            self.backup_on_launch.to_string(),
            self.notifications_enabled.to_string(),
            self.quiet_hours_from.min(23).to_string(),
            self.quiet_hours_to.min(23).to_string(),
            self.retention_per_repo.clamp(1, 1000).to_string(),
            self.close_to_tray.to_string(),
            self.autostart.to_string(),
            self.check_updates_on_launch.to_string(),
        ];
        for (key, value) in KEYS.iter().zip(values) {
            crate::db::settings::set(&conn, key, &value)?;
        }
        Ok(())
    }
}

/// True when `now_hour` is inside the quiet window (wraps across midnight).
#[must_use]
pub fn in_quiet_hours(from: u32, to: u32, now_hour: u32) -> bool {
    if from == to {
        return false;
    }
    if from < to {
        now_hour >= from && now_hour < to
    } else {
        now_hour >= from || now_hour < to
    }
}

fn parse_bool(value: Option<String>, fallback: bool) -> bool {
    value
        .and_then(|value| value.parse().ok())
        .unwrap_or(fallback)
}

fn parse_u32(value: Option<String>, fallback: u32) -> u32 {
    value
        .and_then(|value| value.parse().ok())
        .unwrap_or(fallback)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_round_trip() {
        let db = Db::open_in_memory().expect("db");
        let defaults = Settings::default();
        defaults.save(&db).expect("save");
        assert_eq!(Settings::load(&db).expect("load"), defaults);
    }

    #[test]
    fn empty_database_yields_defaults() {
        let db = Db::open_in_memory().expect("db");
        assert_eq!(Settings::load(&db).expect("load"), Settings::default());
    }

    #[test]
    fn changes_survive_a_reload() {
        let db = Db::open_in_memory().expect("db");
        let mut settings = Settings::load(&db).expect("load");
        settings.schedule_enabled = true;
        settings.schedule_interval_hours = 12;
        settings.destination = "C:/backups".to_owned();
        settings.save(&db).expect("save");

        let reloaded = Settings::load(&db).expect("reload");
        assert!(reloaded.schedule_enabled);
        assert_eq!(reloaded.schedule_interval_hours, 12);
        assert_eq!(reloaded.destination, "C:/backups");
    }

    #[test]
    fn quiet_hours_wrap_across_midnight() {
        assert!(in_quiet_hours(22, 7, 23));
        assert!(in_quiet_hours(22, 7, 3));
        assert!(!in_quiet_hours(22, 7, 12));
        assert!(in_quiet_hours(9, 17, 12));
        assert!(!in_quiet_hours(9, 17, 18));
        assert!(!in_quiet_hours(8, 8, 8));
    }

    #[test]
    fn the_key_list_is_stable() {
        assert_eq!(KEYS.len(), 11);
    }
}
