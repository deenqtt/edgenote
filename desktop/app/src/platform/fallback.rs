//! Linux / generic desktop fallback implementations for platform integration hooks.
//!
//! Used during local Linux development preview and as a compile-safe fallback until
//! platform-specific `windows.rs` and `macos.rs` modules are wired in.

use crate::platform::PlatformError;
use edgenote_core::layout::MonitorRect;
use iced::window;

/// Performs early platform initialization before the `iced` event loop starts.
pub fn init_platform_app() -> Result<(), PlatformError> {
    Ok(())
}

/// Applies native OS window chrome hints (no-op on the generic fallback).
pub fn apply_native_window_chrome(_window: &dyn window::Window) -> Result<(), PlatformError> {
    Ok(())
}

/// Queries OS display monitor rectangles. Returns an empty `Vec` on the fallback so the runtime
/// resolves monitor dimensions from `iced::window::monitor_size` or `DEFAULT_MONITOR`.
pub fn query_monitors() -> Vec<MonitorRect> {
    Vec::new()
}

/// Configures OS launch-at-login registration (no-op on the generic fallback).
pub fn set_autostart(_enabled: bool) -> Result<(), PlatformError> {
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fallback_hooks_succeed_without_error() {
        assert!(init_platform_app().is_ok());
        assert!(query_monitors().is_empty());
        assert!(set_autostart(true).is_ok());
        assert!(set_autostart(false).is_ok());
    }
}
