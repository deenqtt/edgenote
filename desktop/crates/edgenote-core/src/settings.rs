//! User preferences and strict bounds validation for EdgeNote Desktop.

use crate::layout::{DockEdge, MAX_TOP_OFFSET_PERCENT, MIN_TOP_OFFSET_PERCENT};
use serde::{Deserialize, Serialize};

/// Minimum expanded card width in logical pixels.
pub const MIN_CARD_WIDTH: i32 = 240;
/// Maximum expanded card width in logical pixels.
pub const MAX_CARD_WIDTH: i32 = 560;
/// Default expanded card width in logical pixels.
pub const DEFAULT_CARD_WIDTH: i32 = 320;

/// Default vertical distance from the top of the monitor as a percentage.
pub const DEFAULT_TOP_OFFSET_PERCENT: i32 = 10;

/// Minimum allowed maximum auto-height percentage.
pub const MIN_MAX_HEIGHT_PERCENT: i32 = 25;
/// Maximum allowed maximum auto-height percentage.
pub const MAX_MAX_HEIGHT_PERCENT: i32 = 85;
/// Default maximum auto-height percentage.
pub const DEFAULT_MAX_HEIGHT_PERCENT: i32 = 60;

/// Minimum editor font size in logical pixels.
pub const MIN_FONT_SIZE: i32 = 10;
/// Maximum editor font size in logical pixels.
pub const MAX_FONT_SIZE: i32 = 22;
/// Default editor font size in logical pixels.
pub const DEFAULT_FONT_SIZE: i32 = 13;

/// Default global toggle shortcut on macOS.
#[cfg(target_os = "macos")]
pub const DEFAULT_GLOBAL_SHORTCUT: &str = "Cmd+Option+N";
/// Default global toggle shortcut on Windows and Linux.
#[cfg(not(target_os = "macos"))]
pub const DEFAULT_GLOBAL_SHORTCUT: &str = "Ctrl+Alt+N";

/// Preferred visual color theme for the pill and card.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThemePreference {
    #[default]
    Auto,
    Dark,
    Light,
}

/// Persistent desktop application settings stored in `settings.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AppSettings {
    pub edge: DockEdge,
    #[serde(alias = "top_offset_percent")]
    pub top_offset_percent: i32,
    #[serde(alias = "card_width")]
    pub card_width: i32,
    #[serde(alias = "max_height_percent")]
    pub max_height_percent: i32,
    #[serde(alias = "font_size")]
    pub font_size: i32,
    pub theme: ThemePreference,
    pub autostart: bool,
    pub pinned: bool,
    #[serde(alias = "global_shortcut")]
    pub global_shortcut: String,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            edge: DockEdge::Right,
            top_offset_percent: DEFAULT_TOP_OFFSET_PERCENT,
            card_width: DEFAULT_CARD_WIDTH,
            max_height_percent: DEFAULT_MAX_HEIGHT_PERCENT,
            font_size: DEFAULT_FONT_SIZE,
            theme: ThemePreference::Auto,
            autostart: false,
            pinned: false,
            global_shortcut: DEFAULT_GLOBAL_SHORTCUT.to_string(),
        }
    }
}

impl AppSettings {
    /// Returns a copy with all numeric bounds clamped to valid UI ranges.
    pub fn clamped(mut self) -> Self {
        self.top_offset_percent = self
            .top_offset_percent
            .clamp(MIN_TOP_OFFSET_PERCENT, MAX_TOP_OFFSET_PERCENT);
        self.card_width = self.card_width.clamp(MIN_CARD_WIDTH, MAX_CARD_WIDTH);
        self.max_height_percent = self
            .max_height_percent
            .clamp(MIN_MAX_HEIGHT_PERCENT, MAX_MAX_HEIGHT_PERCENT);
        self.font_size = self.font_size.clamp(MIN_FONT_SIZE, MAX_FONT_SIZE);
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_matches_edgenote_spec() {
        let s = AppSettings::default();
        assert_eq!(s.edge, DockEdge::Right);
        assert_eq!(s.top_offset_percent, 10);
        assert_eq!(s.card_width, 320);
        assert_eq!(s.max_height_percent, 60);
        assert_eq!(s.font_size, 13);
        assert_eq!(s.theme, ThemePreference::Auto);
        assert!(!s.autostart);
        assert!(!s.pinned);

        #[cfg(target_os = "macos")]
        assert_eq!(s.global_shortcut, "Cmd+Option+N");
        #[cfg(not(target_os = "macos"))]
        assert_eq!(s.global_shortcut, "Ctrl+Alt+N");
    }

    #[test]
    fn clamped_enforces_all_numeric_ranges() {
        let too_low = AppSettings {
            edge: DockEdge::Left,
            top_offset_percent: -10,
            card_width: 100,
            max_height_percent: 5,
            font_size: 4,
            theme: ThemePreference::Dark,
            autostart: true,
            pinned: true,
            global_shortcut: "Ctrl+Shift+N".to_string(),
        }
        .clamped();

        assert_eq!(too_low.top_offset_percent, 4);
        assert_eq!(too_low.card_width, 240);
        assert_eq!(too_low.max_height_percent, 25);
        assert_eq!(too_low.font_size, 10);
        assert_eq!(too_low.edge, DockEdge::Left);
        assert_eq!(too_low.theme, ThemePreference::Dark);
        assert!(too_low.autostart);
        assert!(too_low.pinned);
        assert_eq!(too_low.global_shortcut, "Ctrl+Shift+N");

        let too_high = AppSettings {
            top_offset_percent: 99,
            card_width: 900,
            max_height_percent: 100,
            font_size: 48,
            ..AppSettings::default()
        }
        .clamped();

        assert_eq!(too_high.top_offset_percent, 86);
        assert_eq!(too_high.card_width, 560);
        assert_eq!(too_high.max_height_percent, 85);
        assert_eq!(too_high.font_size, 22);
    }

    #[test]
    fn partial_and_older_json_upgrades_with_defaults() {
        let empty: AppSettings = serde_json::from_str("{}").expect("empty object");
        assert_eq!(empty, AppSettings::default());

        let partial: AppSettings =
            serde_json::from_str(r#"{"edge":"left","fontSize":18,"theme":"light","pinned":true}"#)
                .expect("partial camelCase");
        assert_eq!(partial.edge, DockEdge::Left);
        assert_eq!(partial.font_size, 18);
        assert_eq!(partial.theme, ThemePreference::Light);
        assert!(partial.pinned);
        assert_eq!(partial.card_width, 320);
        assert_eq!(partial.top_offset_percent, 10);
        assert_eq!(partial.max_height_percent, 60);
        assert!(!partial.autostart);
        assert_eq!(partial.global_shortcut, DEFAULT_GLOBAL_SHORTCUT);

        let snake: AppSettings = serde_json::from_str(
            r#"{"top_offset_percent":25,"card_width":400,"max_height_percent":70,"font_size":15,"global_shortcut":"Alt+N"}"#,
        )
        .expect("snake_case alias");
        assert_eq!(snake.top_offset_percent, 25);
        assert_eq!(snake.card_width, 400);
        assert_eq!(snake.max_height_percent, 70);
        assert_eq!(snake.font_size, 15);
        assert_eq!(snake.global_shortcut, "Alt+N");
    }

    #[test]
    fn settings_roundtrip_json() {
        let original = AppSettings {
            edge: DockEdge::Left,
            top_offset_percent: 33,
            card_width: 420,
            max_height_percent: 75,
            font_size: 16,
            theme: ThemePreference::Dark,
            autostart: true,
            pinned: true,
            global_shortcut: "Ctrl+Alt+E".to_string(),
        };
        let json = serde_json::to_string_pretty(&original).expect("serialize");
        let decoded: AppSettings = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(decoded, original);
    }
}
