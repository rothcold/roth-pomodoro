use crate::settings::Settings;
use rusqlite::{Connection, OptionalExtension};
use std::path::PathBuf;

/// Settings Store trait for abstraction
///
/// Allows mocking database operations in tests.
/// Note: Currently unused, prepared for future dependency injection.
#[allow(dead_code)]
pub trait SettingsStore {
    /// Load user settings from storage
    fn load_settings(&self) -> Settings;

    /// Save user settings to storage
    fn save_settings(&self, settings: &Settings);

    /// Load completed pomodoro count
    fn load_completed_pomodoros(&self) -> u32;

    /// Save completed pomodoro count
    fn save_completed_pomodoros(&self, count: u32);
}

const APP_TABLE_SETTINGS: &str = "app_settings";
const APP_TABLE_COUNTERS: &str = "app_counters";

fn db_path() -> PathBuf {
    match std::env::var("XDG_DATA_HOME") {
        Ok(data_home) if !data_home.is_empty() => PathBuf::from(data_home)
            .join("roth-pomodoro")
            .join("roth-pomodoro.sqlite"),
        _ => {
            let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
            PathBuf::from(home)
                .join(".local")
                .join("share")
                .join("roth-pomodoro")
                .join("roth-pomodoro.sqlite")
        }
    }
}

fn open() -> rusqlite::Result<Connection> {
    let path = db_path();
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }

    Connection::open(path)
}

fn init(conn: &Connection) -> rusqlite::Result<()> {
    conn.execute(
        &format!(
            "CREATE TABLE IF NOT EXISTS {APP_TABLE_SETTINGS} (\
                id INTEGER PRIMARY KEY CHECK (id = 1),\
                work_seconds INTEGER NOT NULL,\
                short_break_seconds INTEGER NOT NULL,\
                long_break_seconds INTEGER NOT NULL,\
                long_break_every INTEGER NOT NULL\
            )"
        ),
        (),
    )?;

    conn.execute(
        &format!(
            "CREATE TABLE IF NOT EXISTS {APP_TABLE_COUNTERS} (\
                id INTEGER PRIMARY KEY CHECK (id = 1),\
                completed_pomodoros INTEGER NOT NULL\
            )"
        ),
        (),
    )?;

    conn.execute(
        &format!(
            "INSERT OR IGNORE INTO {APP_TABLE_SETTINGS} \
                (id, work_seconds, short_break_seconds, long_break_seconds, long_break_every) \
             VALUES (1, ?1, ?2, ?3, ?4)"
        ),
        (
            Settings::default().work_seconds,
            Settings::default().short_break_seconds,
            Settings::default().long_break_seconds,
            Settings::default().long_break_every,
        ),
    )?;

    conn.execute(
        &format!(
            "INSERT OR IGNORE INTO {APP_TABLE_COUNTERS} (id, completed_pomodoros) VALUES (1, 0)"
        ),
        (),
    )?;

    Ok(())
}

pub fn load_settings() -> Settings {
    let Ok(conn) = open() else {
        return Settings::default();
    };
    if init(&conn).is_err() {
        return Settings::default();
    }

    let row = conn
        .query_row(
            &format!(
                "SELECT work_seconds, short_break_seconds, long_break_seconds, long_break_every \
                 FROM {APP_TABLE_SETTINGS} WHERE id = 1"
            ),
            (),
            |r| {
                Ok(Settings {
                    work_seconds: r.get::<_, i64>(0)? as u32,
                    short_break_seconds: r.get::<_, i64>(1)? as u32,
                    long_break_seconds: r.get::<_, i64>(2)? as u32,
                    long_break_every: r.get::<_, i64>(3)? as u32,
                })
            },
        )
        .optional();

    match row {
        Ok(Some(settings)) if settings.long_break_every > 0 => settings,
        _ => Settings::default(),
    }
}

pub fn save_settings(settings: Settings) {
    let Ok(conn) = open() else {
        return;
    };
    if init(&conn).is_err() {
        return;
    }

    let _ = conn.execute(
        &format!(
            "UPDATE {APP_TABLE_SETTINGS} \
             SET work_seconds = ?1, short_break_seconds = ?2, long_break_seconds = ?3, long_break_every = ?4 \
             WHERE id = 1"
        ),
        (
            settings.work_seconds,
            settings.short_break_seconds,
            settings.long_break_seconds,
            settings.long_break_every,
        ),
    );
}

pub fn load_completed_pomodoros() -> u32 {
    let Ok(conn) = open() else {
        return 0;
    };
    if init(&conn).is_err() {
        return 0;
    }

    let row: rusqlite::Result<Option<u32>> = conn
        .query_row(
            &format!("SELECT completed_pomodoros FROM {APP_TABLE_COUNTERS} WHERE id = 1"),
            (),
            |r| Ok(r.get::<_, i64>(0)? as u32),
        )
        .optional();

    row.ok().flatten().unwrap_or(0)
}

pub fn save_completed_pomodoros(completed: u32) {
    let Ok(conn) = open() else {
        return;
    };
    if init(&conn).is_err() {
        return;
    }

    let _ = conn.execute(
        &format!("UPDATE {APP_TABLE_COUNTERS} SET completed_pomodoros = ?1 WHERE id = 1"),
        (completed,),
    );
}

/// Production implementation using SQLite
/// Note: Currently unused, prepared for future dependency injection.
#[allow(dead_code)]
pub struct SqliteSettingsStore;

#[allow(dead_code)]
impl SqliteSettingsStore {
    pub fn new() -> Self {
        Self
    }
}

impl SettingsStore for SqliteSettingsStore {
    fn load_settings(&self) -> Settings {
        load_settings()
    }

    fn save_settings(&self, settings: &Settings) {
        save_settings(*settings)
    }

    fn load_completed_pomodoros(&self) -> u32 {
        load_completed_pomodoros()
    }

    fn save_completed_pomodoros(&self, count: u32) {
        save_completed_pomodoros(count)
    }
}

#[cfg(test)]
pub mod mock {
    use super::{Settings, SettingsStore};
    use std::cell::RefCell;

    /// Mock settings store for testing
    pub struct MockSettingsStore {
        settings: RefCell<Settings>,
        pomodoros: RefCell<u32>,
    }

    impl MockSettingsStore {
        pub fn new() -> Self {
            Self {
                settings: RefCell::new(Settings::default()),
                pomodoros: RefCell::new(0),
            }
        }
    }

    impl SettingsStore for MockSettingsStore {
        fn load_settings(&self) -> Settings {
            *self.settings.borrow()
        }

        fn save_settings(&self, settings: &Settings) {
            *self.settings.borrow_mut() = *settings;
        }

        fn load_completed_pomodoros(&self) -> u32 {
            *self.pomodoros.borrow()
        }

        fn save_completed_pomodoros(&self, count: u32) {
            *self.pomodoros.borrow_mut() = count;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_connection() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        init(&conn).unwrap();
        conn
    }

    #[test]
    fn test_load_settings_empty_db_returns_default() {
        let conn = create_test_connection();

        let settings: Settings = conn
            .query_row(
                &format!(
                    "SELECT work_seconds, short_break_seconds, long_break_seconds, long_break_every \
                     FROM {APP_TABLE_SETTINGS} WHERE id = 1"
                ),
                (),
                |r| {
                    Ok(Settings {
                        work_seconds: r.get::<_, i64>(0)? as u32,
                        short_break_seconds: r.get::<_, i64>(1)? as u32,
                        long_break_seconds: r.get::<_, i64>(2)? as u32,
                        long_break_every: r.get::<_, i64>(3)? as u32,
                    })
                },
            )
            .unwrap();

        assert_eq!(settings.work_seconds, Settings::default().work_seconds);
        assert_eq!(
            settings.short_break_seconds,
            Settings::default().short_break_seconds
        );
        assert_eq!(
            settings.long_break_seconds,
            Settings::default().long_break_seconds
        );
        assert_eq!(
            settings.long_break_every,
            Settings::default().long_break_every
        );
    }

    #[test]
    fn test_save_and_load_settings_roundtrip() {
        let conn = create_test_connection();

        let new_settings = Settings {
            work_seconds: 1800,
            short_break_seconds: 600,
            long_break_seconds: 1200,
            long_break_every: 3,
        };

        conn.execute(
            &format!(
                "UPDATE {APP_TABLE_SETTINGS} \
                 SET work_seconds = ?1, short_break_seconds = ?2, long_break_seconds = ?3, long_break_every = ?4 \
                 WHERE id = 1"
            ),
            (
                new_settings.work_seconds,
                new_settings.short_break_seconds,
                new_settings.long_break_seconds,
                new_settings.long_break_every,
            ),
        ).unwrap();

        let loaded: Settings = conn
            .query_row(
                &format!(
                    "SELECT work_seconds, short_break_seconds, long_break_seconds, long_break_every \
                     FROM {APP_TABLE_SETTINGS} WHERE id = 1"
                ),
                (),
                |r| {
                    Ok(Settings {
                        work_seconds: r.get::<_, i64>(0)? as u32,
                        short_break_seconds: r.get::<_, i64>(1)? as u32,
                        long_break_seconds: r.get::<_, i64>(2)? as u32,
                        long_break_every: r.get::<_, i64>(3)? as u32,
                    })
                },
            )
            .unwrap();

        assert_eq!(loaded.work_seconds, new_settings.work_seconds);
        assert_eq!(loaded.short_break_seconds, new_settings.short_break_seconds);
        assert_eq!(loaded.long_break_seconds, new_settings.long_break_seconds);
        assert_eq!(loaded.long_break_every, new_settings.long_break_every);
    }

    #[test]
    fn test_load_completed_pomodoros_empty_db_returns_zero() {
        let conn = create_test_connection();

        let count: u32 = conn
            .query_row(
                &format!("SELECT completed_pomodoros FROM {APP_TABLE_COUNTERS} WHERE id = 1"),
                (),
                |r| Ok(r.get::<_, i64>(0)? as u32),
            )
            .unwrap();

        assert_eq!(count, 0);
    }

    #[test]
    fn test_save_and_load_completed_pomodoros_roundtrip() {
        let conn = create_test_connection();

        conn.execute(
            &format!("UPDATE {APP_TABLE_COUNTERS} SET completed_pomodoros = ?1 WHERE id = 1"),
            (42,),
        )
        .unwrap();

        let count: u32 = conn
            .query_row(
                &format!("SELECT completed_pomodoros FROM {APP_TABLE_COUNTERS} WHERE id = 1"),
                (),
                |r| Ok(r.get::<_, i64>(0)? as u32),
            )
            .unwrap();

        assert_eq!(count, 42);
    }

    #[test]
    fn test_init_creates_tables() {
        let conn = Connection::open_in_memory().unwrap();
        init(&conn).unwrap();

        // Verify tables exist by querying them
        let settings_exists: i32 = conn
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name=?1",
                (APP_TABLE_SETTINGS,),
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(settings_exists, 1);

        let counters_exists: i32 = conn
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name=?1",
                (APP_TABLE_COUNTERS,),
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(counters_exists, 1);
    }
}
