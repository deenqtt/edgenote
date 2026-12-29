//! macOS native OS integration (`NSApplicationActivationPolicy::Accessory`, Spaces/fullscreen
//! auxiliary window collection behavior, and `NSScreen` coordinate conversion).
//!
//! Pure Cocoa-to-top-left geometry conversion helpers are shared with unit tests on all hosts
//! while AppKit FFI calls are strictly gated under `#[cfg(target_os = "macos")]`.

#[cfg(any(target_os = "macos", test))]
use edgenote_core::layout::MonitorRect;

#[cfg(target_os = "macos")]
use crate::platform::PlatformError;
#[cfg(target_os = "macos")]
use objc2::MainThreadMarker;
#[cfg(target_os = "macos")]
use objc2_app_kit::{
    NSApplication, NSApplicationActivationPolicy, NSScreen, NSView, NSWindowCollectionBehavior,
};
#[cfg(target_os = "macos")]
use raw_window_handle::{RawWindowHandle, WindowHandle};

/// Converts a Cocoa `NSScreen.visibleFrame` rectangle (bottom-left origin relative to the primary
/// screen's bottom-left corner) into top-left [`MonitorRect`] coordinates matching `winit`/`iced`.
#[cfg(any(target_os = "macos", test))]
pub(crate) fn cocoa_visible_frame_to_top_left(
    primary_frame_height: f64,
    origin_x: f64,
    origin_y: f64,
    width: f64,
    height: f64,
) -> Option<MonitorRect> {
    if !primary_frame_height.is_finite()
        || !origin_x.is_finite()
        || !origin_y.is_finite()
        || !width.is_finite()
        || !height.is_finite()
    {
        return None;
    }

    let w = width.round() as i32;
    let h = height.round() as i32;
    if w <= 0 || h <= 0 {
        return None;
    }

    let top_left_y = primary_frame_height - (origin_y + height);
    Some(MonitorRect {
        x: origin_x.round() as i32,
        y: top_left_y.round() as i32,
        width: w,
        height: h,
    })
}

/// Switches `NSApp` to `NSApplicationActivationPolicy::Accessory` so EdgeNote stays out of the
/// macOS Dock and `Cmd+Tab` application switcher while keeping its menu-bar icon and floating card.
#[cfg(target_os = "macos")]
pub fn init_platform_app() -> Result<(), PlatformError> {
    let Some(mtm) = MainThreadMarker::new() else {
        return Err(PlatformError::OperationFailed(
            "init_platform_app must run on the macOS main thread".to_string(),
        ));
    };

    let app = NSApplication::sharedApplication(mtm);
    let _ = app.setActivationPolicy(NSApplicationActivationPolicy::Accessory);
    Ok(())
}

/// Configures the `NSWindow` attached to `handle` so EdgeNote floats across all macOS Spaces and
/// over fullscreen apps (`CanJoinAllSpaces | FullScreenAuxiliary | Stationary`) and re-asserts
/// `Accessory` activation policy after `winit` boots `NSApp`.
#[cfg(target_os = "macos")]
pub fn apply_native_window_chrome(handle: WindowHandle<'_>) -> Result<(), PlatformError> {
    let Some(mtm) = MainThreadMarker::new() else {
        return Err(PlatformError::OperationFailed(
            "apply_native_window_chrome must run on the macOS main thread".to_string(),
        ));
    };

    let RawWindowHandle::AppKit(appkit) = handle.as_raw() else {
        return Err(PlatformError::OperationFailed(
            "expected AppKit window handle on macOS".to_string(),
        ));
    };

    let app = NSApplication::sharedApplication(mtm);
    let _ = app.setActivationPolicy(NSApplicationActivationPolicy::Accessory);

    // SAFETY: `appkit.ns_view` is a live `NSView` pointer borrowed from `iced::window::run` on
    // the macOS main thread (verified by `MainThreadMarker::new()` above) for the duration of
    // this call.
    let ns_view: &NSView = unsafe { appkit.ns_view.cast::<NSView>().as_ref() };
    let Some(ns_window) = ns_view.window() else {
        return Err(PlatformError::OperationFailed(
            "AppKit NSView has no attached NSWindow".to_string(),
        ));
    };

    let behavior = NSWindowCollectionBehavior::CanJoinAllSpaces
        | NSWindowCollectionBehavior::FullScreenAuxiliary
        | NSWindowCollectionBehavior::Stationary;
    ns_window.setCollectionBehavior(behavior);
    Ok(())
}

/// Queries all connected macOS displays via `NSScreen::screens` (primary display first) and
/// converts each screen's `visibleFrame` from Cocoa bottom-left into top-left coordinates.
#[cfg(target_os = "macos")]
pub fn query_monitors() -> Vec<MonitorRect> {
    let Some(mtm) = MainThreadMarker::new() else {
        return Vec::new();
    };

    let screens = NSScreen::screens(mtm);
    let count = screens.count();
    if count == 0 {
        return Vec::new();
    }

    // Apple guarantees `NSScreen.screens[0]` is the primary screen with the menu bar.
    let primary_height = screens.objectAtIndex(0).frame().size.height;
    let mut monitors = Vec::with_capacity(count);
    for idx in 0..count {
        let screen = screens.objectAtIndex(idx);
        let visible = screen.visibleFrame();
        if let Some(rect) = cocoa_visible_frame_to_top_left(
            primary_height,
            visible.origin.x,
            visible.origin.y,
            visible.size.width,
            visible.size.height,
        ) {
            monitors.push(rect);
        }
    }

    monitors
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_primary_cocoa_visible_frame_with_menu_bar_and_dock() {
        // Primary 1440x900 with 25 pt menu bar at top and 55 pt Dock at bottom
        // -> Cocoa visibleFrame = (0, 55, 1440, 820)
        assert_eq!(
            cocoa_visible_frame_to_top_left(900.0, 0.0, 55.0, 1440.0, 820.0),
            Some(MonitorRect {
                x: 0,
                y: 25,
                width: 1440,
                height: 820,
            })
        );
    }

    #[test]
    fn converts_secondary_cocoa_display_positioned_to_right_and_taller() {
        // Primary height = 900; secondary 1920x1080 bottom-aligned with 25 pt menu bar
        // -> Cocoa visibleFrame = (1440, 0, 1920, 1055)
        // -> top-left y = 900 - 1055 = -155
        assert_eq!(
            cocoa_visible_frame_to_top_left(900.0, 1440.0, 0.0, 1920.0, 1055.0),
            Some(MonitorRect {
                x: 1440,
                y: -155,
                width: 1920,
                height: 1055,
            })
        );
    }

    #[test]
    fn rejects_invalid_or_empty_cocoa_frames() {
        assert_eq!(
            cocoa_visible_frame_to_top_left(900.0, 0.0, 0.0, 0.0, 900.0),
            None
        );
        assert_eq!(
            cocoa_visible_frame_to_top_left(f64::NAN, 0.0, 0.0, 1440.0, 900.0),
            None
        );
    }
}
