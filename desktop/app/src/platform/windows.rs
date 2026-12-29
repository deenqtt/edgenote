//! Windows native OS integration (`WS_EX_TOOLWINDOW` + multi-monitor work-area enumeration).
//!
//! Pure bitmask and DPI coordinate conversion helpers are shared with unit tests on all hosts
//! while Win32 FFI calls are strictly gated under `#[cfg(target_os = "windows")]`.

#[cfg(any(target_os = "windows", test))]
use edgenote_core::layout::MonitorRect;

#[cfg(target_os = "windows")]
use crate::platform::PlatformError;
#[cfg(target_os = "windows")]
use raw_window_handle::{RawWindowHandle, WindowHandle};
#[cfg(target_os = "windows")]
use std::mem::size_of;
#[cfg(target_os = "windows")]
use std::ptr;
#[cfg(target_os = "windows")]
use windows_sys::core::BOOL;
#[cfg(target_os = "windows")]
use windows_sys::Win32::Foundation::{HWND, LPARAM, RECT};
#[cfg(target_os = "windows")]
use windows_sys::Win32::Graphics::Gdi::{
    EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR, MONITORINFO,
};
#[cfg(target_os = "windows")]
use windows_sys::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
#[cfg(target_os = "windows")]
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GetWindowLongPtrW, IsWindowVisible, SetWindowLongPtrW, SetWindowPos, ShowWindow, GWL_EXSTYLE,
    MONITORINFOF_PRIMARY, SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER,
    SW_HIDE, SW_SHOWNA, WS_EX_APPWINDOW, WS_EX_TOOLWINDOW,
};

#[cfg(target_os = "windows")]
const WIN32_WS_EX_TOOLWINDOW: isize = WS_EX_TOOLWINDOW as isize;
#[cfg(not(target_os = "windows"))]
#[cfg(test)]
const WIN32_WS_EX_TOOLWINDOW: isize = 0x0000_0080;

#[cfg(target_os = "windows")]
const WIN32_WS_EX_APPWINDOW: isize = WS_EX_APPWINDOW as isize;
#[cfg(not(target_os = "windows"))]
#[cfg(test)]
const WIN32_WS_EX_APPWINDOW: isize = 0x0004_0000;

#[cfg(any(target_os = "windows", test))]
const STANDARD_DPI: f64 = 96.0;

/// Sets `WS_EX_TOOLWINDOW` and clears `WS_EX_APPWINDOW` on a Win32 extended window style mask.
#[cfg(any(target_os = "windows", test))]
pub(crate) fn compute_toolwindow_ex_style(current: isize) -> isize {
    (current | WIN32_WS_EX_TOOLWINDOW) & !WIN32_WS_EX_APPWINDOW
}

/// Converts a Win32 physical work-area `RECT` and effective per-monitor DPI into a logical DIP
/// [`MonitorRect`]. Returns `None` if the resulting dimensions are non-positive.
///
/// **Mixed-DPI multi-monitor caveat:** Dividing each monitor's virtual-screen origin (`left`,
/// `top`) independently by its own effective DPI yields exact logical bounds for single-monitor
/// and uniform-DPI multi-monitor setups, while on heterogeneous mixed-DPI arrangements adjacent
/// monitor origins can exhibit small logical-space offsets relative to Win32's physical virtual
/// desktop coordinate grid (matching `winit`'s per-monitor logical position scaling).
#[cfg(any(target_os = "windows", test))]
pub(crate) fn physical_work_rect_to_logical(
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
    dpi_x: u32,
    dpi_y: u32,
) -> Option<MonitorRect> {
    let scale_x = if dpi_x == 0 {
        1.0
    } else {
        f64::from(dpi_x) / STANDARD_DPI
    };
    let scale_y = if dpi_y == 0 {
        1.0
    } else {
        f64::from(dpi_y) / STANDARD_DPI
    };

    let x = (f64::from(left) / scale_x).round() as i32;
    let y = (f64::from(top) / scale_y).round() as i32;
    let width = (f64::from(right.saturating_sub(left)) / scale_x).round() as i32;
    let height = (f64::from(bottom.saturating_sub(top)) / scale_y).round() as i32;

    if width <= 0 || height <= 0 {
        return None;
    }

    Some(MonitorRect {
        x,
        y,
        width,
        height,
    })
}

/// Orders collected `(is_primary, MonitorRect)` entries with the primary monitor first,
/// preserving relative enumeration order among secondary monitors.
#[cfg(any(target_os = "windows", test))]
pub(crate) fn order_monitors_primary_first(entries: Vec<(bool, MonitorRect)>) -> Vec<MonitorRect> {
    let mut primary = Vec::new();
    let mut secondary = Vec::new();
    for (is_primary, rect) in entries {
        if is_primary {
            primary.push(rect);
        } else {
            secondary.push(rect);
        }
    }
    primary.extend(secondary);
    primary
}

/// Performs early Windows app initialization (no-op; Win32 styles apply once the `HWND` exists).
#[cfg(target_os = "windows")]
pub fn init_platform_app() -> Result<(), PlatformError> {
    Ok(())
}

/// Marks the floating EdgeNote `HWND` with `WS_EX_TOOLWINDOW` (and clears `WS_EX_APPWINDOW`)
/// so the pill/card stays out of the Windows Taskbar and Alt-Tab switcher.
#[cfg(target_os = "windows")]
pub fn apply_native_window_chrome(handle: WindowHandle<'_>) -> Result<(), PlatformError> {
    let RawWindowHandle::Win32(win32) = handle.as_raw() else {
        return Err(PlatformError::OperationFailed(
            "expected Win32 window handle on Windows".to_string(),
        ));
    };

    let hwnd = win32.hwnd.get() as HWND;
    // SAFETY: `hwnd` is a live Win32 window handle borrowed from `iced::window::run` on the UI
    // thread for the duration of this call. Hiding a visible window before modifying
    // `WS_EX_TOOLWINDOW` / `WS_EX_APPWINDOW`, refreshing cached styles via `SetWindowPos`
    // (`SWP_FRAMECHANGED`), and restoring visibility with `SW_SHOWNA` ensures Windows 10/11
    // reliably removes the shell Taskbar button without stealing focus.
    unsafe {
        let was_visible = IsWindowVisible(hwnd) != 0;
        if was_visible {
            let _ = ShowWindow(hwnd, SW_HIDE);
        }

        let current_style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        let next_style = compute_toolwindow_ex_style(current_style);
        let _ = SetWindowLongPtrW(hwnd, GWL_EXSTYLE, next_style);
        let pos_ok = SetWindowPos(
            hwnd,
            ptr::null_mut(),
            0,
            0,
            0,
            0,
            SWP_FRAMECHANGED | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
        ) != 0;

        if was_visible {
            let _ = ShowWindow(hwnd, SW_SHOWNA);
        }

        if !pos_ok {
            return Err(PlatformError::OperationFailed(
                "SetWindowPos(SWP_FRAMECHANGED) failed while applying WS_EX_TOOLWINDOW".to_string(),
            ));
        }
    }

    Ok(())
}

/// Enumerates connected Windows displays via `EnumDisplayMonitors` + `GetMonitorInfoW` and
/// converts each monitor's work area (`rcWork`) to logical DIP coordinates with the primary
/// monitor placed first.
#[cfg(target_os = "windows")]
pub fn query_monitors() -> Vec<MonitorRect> {
    let mut entries: Vec<(bool, MonitorRect)> = Vec::new();
    let lparam = (&mut entries as *mut Vec<(bool, MonitorRect)>) as LPARAM;

    // SAFETY: `EnumDisplayMonitors` invokes `enum_monitor_cb` synchronously before returning, so
    // `entries` stays valid and exclusively borrowed for the entire Win32 enumeration call.
    unsafe {
        let _ = EnumDisplayMonitors(ptr::null_mut(), ptr::null(), Some(enum_monitor_cb), lparam);
    }

    order_monitors_primary_first(entries)
}

#[cfg(target_os = "windows")]
#[deny(unsafe_op_in_unsafe_fn)]
unsafe extern "system" fn enum_monitor_cb(
    hmonitor: HMONITOR,
    _hdc: HDC,
    _clip_rect: *mut RECT,
    lparam: LPARAM,
) -> BOOL {
    if lparam == 0 {
        return 1;
    }

    let zero_rect = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    let mut info = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        rcMonitor: zero_rect,
        rcWork: zero_rect,
        dwFlags: 0,
    };
    // SAFETY: `hmonitor` is supplied by Win32 `EnumDisplayMonitors` and `info.cbSize` matches
    // `size_of::<MONITORINFO>()`.
    if unsafe { GetMonitorInfoW(hmonitor, &mut info) } == 0 {
        return 1;
    }

    let mut dpi_x: u32 = 96;
    let mut dpi_y: u32 = 96;
    // SAFETY: `GetDpiForMonitor` writes valid `u32` effective DPI values when it returns `S_OK` (0).
    let hr = unsafe { GetDpiForMonitor(hmonitor, MDT_EFFECTIVE_DPI, &mut dpi_x, &mut dpi_y) };
    if hr != 0 || dpi_x == 0 || dpi_y == 0 {
        dpi_x = 96;
        dpi_y = 96;
    }

    let is_primary = (info.dwFlags & MONITORINFOF_PRIMARY) != 0;
    if let Some(rect) = physical_work_rect_to_logical(
        info.rcWork.left,
        info.rcWork.top,
        info.rcWork.right,
        info.rcWork.bottom,
        dpi_x,
        dpi_y,
    ) {
        // SAFETY: `lparam` points to the live `Vec<(bool, MonitorRect)>` owned by `query_monitors`
        // on the same thread for the duration of `EnumDisplayMonitors`.
        let collected = unsafe { &mut *(lparam as *mut Vec<(bool, MonitorRect)>) };
        collected.push((is_primary, rect));
    }

    1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toolwindow_ex_style_sets_toolwindow_and_clears_appwindow() {
        let with_app = WIN32_WS_EX_APPWINDOW | 0x0000_0008; // WS_EX_TOPMOST
        let updated = compute_toolwindow_ex_style(with_app);
        assert_ne!(updated & WIN32_WS_EX_TOOLWINDOW, 0);
        assert_eq!(updated & WIN32_WS_EX_APPWINDOW, 0);
        assert_ne!(updated & 0x0000_0008, 0);
    }

    #[test]
    fn physical_work_rect_converts_96_and_150_percent_dpi() {
        assert_eq!(
            physical_work_rect_to_logical(0, 0, 1920, 1040, 96, 96),
            Some(MonitorRect {
                x: 0,
                y: 0,
                width: 1920,
                height: 1040,
            })
        );

        // 150% HiDPI (144 DPI): 2880x1620 physical -> 1920x1080 logical
        assert_eq!(
            physical_work_rect_to_logical(0, 0, 2880, 1560, 144, 144),
            Some(MonitorRect {
                x: 0,
                y: 0,
                width: 1920,
                height: 1040,
            })
        );

        // Zero DPI falls back safely to 1.0 scale; degenerate rects return None
        assert_eq!(
            physical_work_rect_to_logical(1920, 0, 3840, 1080, 0, 0),
            Some(MonitorRect {
                x: 1920,
                y: 0,
                width: 1920,
                height: 1080,
            })
        );
        assert_eq!(
            physical_work_rect_to_logical(100, 100, 100, 200, 96, 96),
            None
        );
    }

    #[test]
    fn order_monitors_places_primary_first_and_preserves_secondary_order() {
        let left = MonitorRect {
            x: -1920,
            y: 0,
            width: 1920,
            height: 1080,
        };
        let primary = MonitorRect {
            x: 0,
            y: 0,
            width: 2560,
            height: 1400,
        };
        let right = MonitorRect {
            x: 2560,
            y: 0,
            width: 1920,
            height: 1080,
        };

        let ordered =
            order_monitors_primary_first(vec![(false, left), (true, primary), (false, right)]);
        assert_eq!(ordered, vec![primary, left, right]);
    }
}
