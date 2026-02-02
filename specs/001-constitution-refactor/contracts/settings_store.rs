/// Settings Store Contract
/// 
/// 定义设置持久化的抽象接口，允许在测试中使用内存数据库。

use crate::settings::Settings;

/// 设置存储 trait
/// 
/// 抽象数据库操作，便于测试时替换为内存实现。
pub trait SettingsStore {
    /// 加载用户设置
    /// 
    /// 如果数据库不可用或数据损坏，返回默认设置。
    fn load_settings(&self) -> Settings;
    
    /// 保存用户设置
    /// 
    /// 如果保存失败，静默处理（记录日志但不中断程序）。
    fn save_settings(&self, settings: &Settings);
    
    /// 加载已完成的番茄数
    /// 
    /// 如果数据库不可用，返回 0。
    fn load_completed_pomodoros(&self) -> u32;
    
    /// 保存已完成的番茄数
    /// 
    /// 如果保存失败，静默处理。
    fn save_completed_pomodoros(&self, count: u32);
}

/// 生产环境实现：使用 SQLite 持久化
/// 
/// # Example
/// ```ignore
/// let store = SqliteSettingsStore::new();
/// let settings = store.load_settings();
/// store.save_settings(&settings);
/// ```
pub struct SqliteSettingsStore {
    db_path: std::path::PathBuf,
}

impl SqliteSettingsStore {
    /// 创建新的 SQLite 存储
    /// 
    /// 使用默认路径：`~/.local/share/roth-pomodoro/roth-pomodoro.sqlite`
    pub fn new() -> Self {
        Self {
            db_path: Self::default_db_path(),
        }
    }
    
    /// 使用自定义路径创建存储（用于测试）
    pub fn with_path(path: std::path::PathBuf) -> Self {
        Self { db_path: path }
    }
    
    fn default_db_path() -> std::path::PathBuf {
        match std::env::var("XDG_DATA_HOME") {
            Ok(data_home) if !data_home.is_empty() => {
                std::path::PathBuf::from(data_home)
                    .join("roth-pomodoro")
                    .join("roth-pomodoro.sqlite")
            }
            _ => {
                let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
                std::path::PathBuf::from(home)
                    .join(".local")
                    .join("share")
                    .join("roth-pomodoro")
                    .join("roth-pomodoro.sqlite")
            }
        }
    }
    
    fn open_connection(&self) -> Option<rusqlite::Connection> {
        if let Some(parent) = self.db_path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        rusqlite::Connection::open(&self.db_path).ok()
    }
    
    fn init_tables(conn: &rusqlite::Connection) -> rusqlite::Result<()> {
        conn.execute(
            "CREATE TABLE IF NOT EXISTS app_settings (
                id INTEGER PRIMARY KEY CHECK (id = 1),
                work_seconds INTEGER NOT NULL,
                short_break_seconds INTEGER NOT NULL,
                long_break_seconds INTEGER NOT NULL,
                long_break_every INTEGER NOT NULL
            )",
            (),
        )?;
        
        conn.execute(
            "CREATE TABLE IF NOT EXISTS app_counters (
                id INTEGER PRIMARY KEY CHECK (id = 1),
                completed_pomodoros INTEGER NOT NULL
            )",
            (),
        )?;
        
        // Insert default values if not exists
        let defaults = Settings::default();
        conn.execute(
            "INSERT OR IGNORE INTO app_settings 
             (id, work_seconds, short_break_seconds, long_break_seconds, long_break_every) 
             VALUES (1, ?1, ?2, ?3, ?4)",
            (
                defaults.work_seconds,
                defaults.short_break_seconds,
                defaults.long_break_seconds,
                defaults.long_break_every,
            ),
        )?;
        
        conn.execute(
            "INSERT OR IGNORE INTO app_counters (id, completed_pomodoros) VALUES (1, 0)",
            (),
        )?;
        
        Ok(())
    }
}

impl SettingsStore for SqliteSettingsStore {
    fn load_settings(&self) -> Settings {
        let Some(conn) = self.open_connection() else {
            eprintln!("Warning: Could not open database, using defaults");
            return Settings::default();
        };
        
        if Self::init_tables(&conn).is_err() {
            eprintln!("Warning: Could not initialize database, using defaults");
            return Settings::default();
        }
        
        conn.query_row(
            "SELECT work_seconds, short_break_seconds, long_break_seconds, long_break_every 
             FROM app_settings WHERE id = 1",
            (),
            |row| {
                Ok(Settings {
                    work_seconds: row.get::<_, i64>(0)? as u32,
                    short_break_seconds: row.get::<_, i64>(1)? as u32,
                    long_break_seconds: row.get::<_, i64>(2)? as u32,
                    long_break_every: row.get::<_, i64>(3)? as u32,
                })
            },
        )
        .unwrap_or_else(|_| Settings::default())
    }
    
    fn save_settings(&self, settings: &Settings) {
        let Some(conn) = self.open_connection() else {
            eprintln!("Warning: Could not open database for saving");
            return;
        };
        
        if Self::init_tables(&conn).is_err() {
            eprintln!("Warning: Could not initialize database for saving");
            return;
        }
        
        let _ = conn.execute(
            "UPDATE app_settings 
             SET work_seconds = ?1, short_break_seconds = ?2, 
                 long_break_seconds = ?3, long_break_every = ?4 
             WHERE id = 1",
            (
                settings.work_seconds,
                settings.short_break_seconds,
                settings.long_break_seconds,
                settings.long_break_every,
            ),
        );
    }
    
    fn load_completed_pomodoros(&self) -> u32 {
        let Some(conn) = self.open_connection() else {
            return 0;
        };
        
        if Self::init_tables(&conn).is_err() {
            return 0;
        }
        
        conn.query_row(
            "SELECT completed_pomodoros FROM app_counters WHERE id = 1",
            (),
            |row| Ok(row.get::<_, i64>(0)? as u32),
        )
        .unwrap_or(0)
    }
    
    fn save_completed_pomodoros(&self, count: u32) {
        let Some(conn) = self.open_connection() else {
            return;
        };
        
        if Self::init_tables(&conn).is_err() {
            return;
        }
        
        let _ = conn.execute(
            "UPDATE app_counters SET completed_pomodoros = ?1 WHERE id = 1",
            (count,),
        );
    }
}

/// 测试用 Mock 实现
#[cfg(test)]
pub mod mock {
    use super::{Settings, SettingsStore};
    use std::cell::RefCell;
    
    /// Mock 设置存储，使用内存保存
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
        
        pub fn with_settings(settings: Settings) -> Self {
            Self {
                settings: RefCell::new(settings),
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
    
    #[test]
    fn test_mock_store_returns_default_settings() {
        let store = mock::MockSettingsStore::new();
        let settings = store.load_settings();
        assert_eq!(settings.work_seconds, Settings::default().work_seconds);
    }
    
    #[test]
    fn test_mock_store_saves_and_loads_settings() {
        let store = mock::MockSettingsStore::new();
        let new_settings = Settings {
            work_seconds: 1800,
            short_break_seconds: 600,
            long_break_seconds: 1200,
            long_break_every: 3,
        };
        
        store.save_settings(&new_settings);
        let loaded = store.load_settings();
        
        assert_eq!(loaded.work_seconds, 1800);
        assert_eq!(loaded.long_break_every, 3);
    }
    
    #[test]
    fn test_mock_store_saves_and_loads_pomodoros() {
        let store = mock::MockSettingsStore::new();
        
        assert_eq!(store.load_completed_pomodoros(), 0);
        
        store.save_completed_pomodoros(5);
        assert_eq!(store.load_completed_pomodoros(), 5);
    }
}
