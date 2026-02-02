#[derive(Debug, Clone, Copy)]
pub enum Screen {
    Timer,
    Settings,
}

#[derive(Debug, Clone, Copy)]
pub struct Settings {
    pub work_seconds: u32,
    pub short_break_seconds: u32,
    pub long_break_seconds: u32,
    pub long_break_every: u32,
}

impl Settings {
    pub const DEFAULT_LONG_BREAK_EVERY: u32 = 4;
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            work_seconds: super::WORK_LENGTH,
            short_break_seconds: super::BREAK_LENGTH,
            long_break_seconds: super::LONG_BREAK_LENGTH,
            long_break_every: Self::DEFAULT_LONG_BREAK_EVERY,
        }
    }
}

#[derive(Debug, Clone)]
pub struct SettingsDraft {
    pub work_minutes: String,
    pub short_break_minutes: String,
    pub long_break_minutes: String,
    pub long_break_every: String,
}

impl SettingsDraft {
    pub fn from_settings(settings: Settings) -> Self {
        Self {
            work_minutes: (settings.work_seconds / 60).to_string(),
            short_break_minutes: (settings.short_break_seconds / 60).to_string(),
            long_break_minutes: (settings.long_break_seconds / 60).to_string(),
            long_break_every: settings.long_break_every.to_string(),
        }
    }

    pub fn parse(&self) -> Option<Settings> {
        let work_minutes: u32 = self.work_minutes.trim().parse().ok()?;
        let short_break_minutes: u32 = self.short_break_minutes.trim().parse().ok()?;
        let long_break_minutes: u32 = self.long_break_minutes.trim().parse().ok()?;
        let long_break_every: u32 = self.long_break_every.trim().parse().ok()?;

        if work_minutes == 0
            || short_break_minutes == 0
            || long_break_minutes == 0
            || long_break_every == 0
        {
            return None;
        }

        Some(Settings {
            work_seconds: work_minutes.saturating_mul(60),
            short_break_seconds: short_break_minutes.saturating_mul(60),
            long_break_seconds: long_break_minutes.saturating_mul(60),
            long_break_every,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_settings_default_values_correct() {
        let settings = Settings::default();
        assert_eq!(settings.work_seconds, crate::WORK_LENGTH);
        assert_eq!(settings.short_break_seconds, crate::BREAK_LENGTH);
        assert_eq!(settings.long_break_seconds, crate::LONG_BREAK_LENGTH);
        assert_eq!(
            settings.long_break_every,
            Settings::DEFAULT_LONG_BREAK_EVERY
        );
    }

    #[test]
    fn test_settings_draft_parse_valid_input_returns_settings() {
        let draft = SettingsDraft {
            work_minutes: "25".to_string(),
            short_break_minutes: "5".to_string(),
            long_break_minutes: "15".to_string(),
            long_break_every: "4".to_string(),
        };

        let settings = draft.parse().expect("Should parse valid input");
        assert_eq!(settings.work_seconds, 1500);
        assert_eq!(settings.short_break_seconds, 300);
        assert_eq!(settings.long_break_seconds, 900);
        assert_eq!(settings.long_break_every, 4);
    }

    #[test]
    fn test_settings_draft_parse_zero_value_returns_none() {
        let draft = SettingsDraft {
            work_minutes: "0".to_string(),
            short_break_minutes: "5".to_string(),
            long_break_minutes: "15".to_string(),
            long_break_every: "4".to_string(),
        };
        assert!(draft.parse().is_none());

        let draft = SettingsDraft {
            work_minutes: "25".to_string(),
            short_break_minutes: "0".to_string(),
            long_break_minutes: "15".to_string(),
            long_break_every: "4".to_string(),
        };
        assert!(draft.parse().is_none());
    }

    #[test]
    fn test_settings_draft_parse_invalid_string_returns_none() {
        let draft = SettingsDraft {
            work_minutes: "abc".to_string(),
            short_break_minutes: "5".to_string(),
            long_break_minutes: "15".to_string(),
            long_break_every: "4".to_string(),
        };
        assert!(draft.parse().is_none());

        let draft = SettingsDraft {
            work_minutes: "".to_string(),
            short_break_minutes: "5".to_string(),
            long_break_minutes: "15".to_string(),
            long_break_every: "4".to_string(),
        };
        assert!(draft.parse().is_none());
    }

    #[test]
    fn test_settings_draft_from_settings_roundtrip() {
        let original = Settings {
            work_seconds: 1800,
            short_break_seconds: 600,
            long_break_seconds: 1200,
            long_break_every: 3,
        };

        let draft = SettingsDraft::from_settings(original);
        let parsed = draft.parse().expect("Should parse back");

        assert_eq!(parsed.work_seconds, original.work_seconds);
        assert_eq!(parsed.short_break_seconds, original.short_break_seconds);
        assert_eq!(parsed.long_break_seconds, original.long_break_seconds);
        assert_eq!(parsed.long_break_every, original.long_break_every);
    }
}
