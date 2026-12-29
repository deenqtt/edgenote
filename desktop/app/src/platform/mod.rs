//! Cross-OS platform integration boundary.
//!
//! Isolates OS-specific window chrome (`WS_EX_TOOLWINDOW` on Windows,
//! `ActivationPolicy::Accessory` + `CanJoinAllSpaces | FullScreenAuxiliary | Stationary` on macOS),
//! multi-monitor display enumeration, native system tray / global hotkey services, single-instance
//! lock naming, and Launch-at-Login behind clean hooks.

#[cfg(not(any(target_os = "windows", target_os = "macos")))]
mod fallback;
mod macos;
mod tray;
mod windows;

pub use tray::{
    command_sender, command_subscription, decode_png_rgba, load_window_icon, route_hotkey_event,
    route_menu_id, DesktopCommand, DesktopServices, APP_ICON_PNG, MENU_ID_QUIT, MENU_ID_SETTINGS,
    MENU_ID_SWITCH_EDGE, MENU_ID_TOGGLE, TRAY_ICON_PNG,
};

use crate::state::DEFAULT_MONITOR;
use edgenote_core::layout::MonitorRect;
use iced::Size;
use raw_window_handle::WindowHandle;
use std::fmt;

/// Canonical single-instance identifier for EdgeNote Desktop.
pub const SINGLE_INSTANCE_ID: &str = "dev.deenqtt.edgenote";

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

/// Returns the platform-appropriate identifier/path passed to `single_instance::SingleInstance::new`.
///
/// On macOS, `single-instance` opens and `flock`s the string as a filesystem path; placing it in
/// `std::env::temp_dir()` ensures it succeeds even when launched from a read-only `.app` bundle
/// whose working directory is `/`.
pub fn single_instance_lock_name() -> String {
    #[cfg(target_os = "macos")]
    {
        std::env::temp_dir()
            .join(format!("{SINGLE_INSTANCE_ID}.lock"))
            .to_string_lossy()
            .into_owned()
    }
    #[cfg(not(target_os = "macos"))]
    {
        SINGLE_INSTANCE_ID.to_string()
    }
}

/// Performs early OS-level app setup before launching the `iced` window loop.
pub fn init_platform_app() -> Result<(), PlatformError> {
    #[cfg(target_os = "windows")]
    {
        windows::init_platform_app()
    }
    #[cfg(target_os = "macos")]
    {
        macos::init_platform_app()
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        fallback::init_platform_app()
    }
}

/// Applies native OS window chrome to the primary floating window handle.
pub fn apply_native_window_chrome(handle: WindowHandle<'_>) -> Result<(), PlatformError> {
    #[cfg(target_os = "windows")]
    {
        windows::apply_native_window_chrome(handle)
    }
    #[cfg(target_os = "macos")]
    {
        macos::apply_native_window_chrome(handle)
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        fallback::apply_native_window_chrome(handle)
    }
}

/// Queries logical virtual-desktop work-area rectangles for all connected monitors (primary first).
pub fn primary_and_all_monitors() -> Vec<MonitorRect> {
    #[cfg(target_os = "windows")]
    {
        windows::query_monitors()
    }
    #[cfg(target_os = "macos")]
    {
        macos::query_monitors()
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        fallback::query_monitors()
    }
}

/// Queries logical virtual-desktop rectangles for all connected monitors (alias of
/// [`primary_and_all_monitors`]).
pub fn query_monitors() -> Vec<MonitorRect> {
    primary_and_all_monitors()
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
    #[cfg(any(target_os = "windows", target_os = "macos"))]
    {
        tray::set_autostart_native(enabled)
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        fallback::set_autostart(enabled)
    }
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

    #[test]
    fn single_instance_lock_name_contains_canonical_id() {
        let name = single_instance_lock_name();
        assert!(name.contains(SINGLE_INSTANCE_ID));
    }
}
