//! Cross-OS platform integration boundary.
//!
//! Isolates OS-specific window chrome (`WS_EX_TOOLWINDOW` on Windows,
//! `ActivationPolicy::Accessory` + `CanJoinAllSpaces | FullScreenAuxiliary` on macOS),
//! multi-monitor display enumeration, and Launch-at-Login behind clean hooks so
//! platform-specific implementations (`windows.rs`, `macos.rs`, `tray.rs`) drop in
//! without modifying `main.rs` or any UI view.

mod fallback;

use crate::state::DEFAULT_MONITOR;
use edgenote_core::layout::MonitorRect;
use iced::{window, Size};
use std::fmt;

/// Error returned by a platform integration hook.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlatformError {
    /// Platform operation failed with a human-readable diagnostic message.
    OperationFailed(String),
}

impl fmt::Display for PlatformError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OperationFailed(msg) => write!(f, "platform integration error: {msg}"),
        }
    }
}

impl std::error::Error for PlatformError {}

/// Performs early OS-level app setup before launching the `iced` window loop.
pub fn init_platform_app() -> Result<(), PlatformError> {
    fallback::init_platform_app()
}

/// Applies native OS window chrome to the primary floating window handle.
pub fn apply_native_window_chrome(window: &dyn window::Window) -> Result<(), PlatformError> {
    fallback::apply_native_window_chrome(window)
}

/// Queries logical virtual-desktop rectangles for all connected monitors.
pub fn query_monitors() -> Vec<MonitorRect> {
    fallback::query_monitors()
}

/// Resolves a non-empty list of monitor rectangles from OS enumeration, `iced` window monitor
/// size fallback, or [`DEFAULT_MONITOR`].
pub fn resolve_monitors(
    queried: Vec<MonitorRect>,
    fallback_size: Option<Size>,
) -> Vec<MonitorRect> {
    if !queried.is_empty() {
        return queried;
    }

    if let Some(size) = fallback_size {
        if size.width.is_finite()
            && size.height.is_finite()
            && size.width >= 320.0
            && size.height >= 240.0
        {
            return vec![MonitorRect {
                x: 0,
                y: 0,
                width: size.width.round() as i32,
                height: size.height.round() as i32,
            }];
        }
    }

    vec![DEFAULT_MONITOR]
}

/// Enables or disables OS Launch-at-Login registration.
pub fn set_autostart(enabled: bool) -> Result<(), PlatformError> {
    fallback::set_autostart(enabled)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolve_monitors_prefers_os_list_then_window_size_then_default() {
        let custom = vec![MonitorRect {
            x: 1920,
            y: 0,
            width: 2560,
            height: 1440,
        }];
        assert_eq!(
            resolve_monitors(custom.clone(), Some(Size::new(1280.0, 720.0))),
            custom
        );

        assert_eq!(
            resolve_monitors(Vec::new(), Some(Size::new(2560.0, 1440.0))),
            vec![MonitorRect {
                x: 0,
                y: 0,
                width: 2560,
                height: 1440,
            }]
        );

        assert_eq!(resolve_monitors(Vec::new(), None), vec![DEFAULT_MONITOR]);
        assert_eq!(
            resolve_monitors(Vec::new(), Some(Size::new(0.0, 0.0))),
            vec![DEFAULT_MONITOR]
        );
        assert_eq!(
            resolve_monitors(Vec::new(), Some(Size::new(f32::NAN, 1080.0))),
            vec![DEFAULT_MONITOR]
        );
    }

    #[test]
    fn platform_error_formats_human_readable_message() {
        let err = PlatformError::OperationFailed("registry access denied".to_string());
        assert_eq!(
            err.to_string(),
            "platform integration error: registry access denied"
        );
    }
}
