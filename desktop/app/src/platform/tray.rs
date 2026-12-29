//! Event-driven system tray / menu bar, global hotkey, icon decoding, and native autostart.
//!
//! Zero idle polling: OS tray menu callbacks (`MenuEvent::set_event_handler`) and global hotkey
//! callbacks (`GlobalHotKeyEvent::set_event_handler`) push [`DesktopCommand`] values into an
//! unbounded `tokio::sync::mpsc` channel consumed asynchronously by [`command_subscription`].

use crate::platform::PlatformError;
use iced::futures::SinkExt;
use iced::{window, Subscription};
use std::io::Cursor;
use std::sync::{Mutex, OnceLock};
use tokio::sync::mpsc::{self, UnboundedReceiver, UnboundedSender};

#[cfg(any(target_os = "windows", target_os = "macos"))]
use global_hotkey::hotkey::{Code, HotKey, Modifiers};
#[cfg(any(target_os = "windows", target_os = "macos"))]
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};
#[cfg(any(target_os = "windows", target_os = "macos"))]
use std::sync::Arc;
#[cfg(any(target_os = "windows", target_os = "macos"))]
use tray_icon::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
#[cfg(any(target_os = "windows", target_os = "macos"))]
use tray_icon::{Icon as TrayNativeIcon, TrayIcon, TrayIconBuilder};

/// Embedded 32×32 PNG icon used for the Windows system tray and macOS menu bar.
pub const TRAY_ICON_PNG: &[u8] = include_bytes!("../../assets/tray.png");

/// Embedded 512×512 PNG application icon used for window/task-switcher chrome.
pub const APP_ICON_PNG: &[u8] = include_bytes!("../../assets/icon.png");

/// Stable tray-icon GUID on Windows so the shell preserves pinned/overflow tray placement across
/// installer updates (`dev.deenqtt.edgenote` fixed UUID v4).
#[cfg(target_os = "windows")]
const EDGENOTE_TRAY_GUID: u128 = 0x8d4a_7f2b_5e9c_41c3_9a18_6f2d_4e55_01b7;

/// Tray menu item identifier for toggling the floating EdgeNote card.
pub const MENU_ID_TOGGLE: &str = "edgenote.toggle";
/// Tray menu item identifier for switching between left and right screen edges.
pub const MENU_ID_SWITCH_EDGE: &str = "edgenote.switch_edge";
/// Tray menu item identifier for opening inline Settings.
pub const MENU_ID_SETTINGS: &str = "edgenote.settings";
/// Tray menu item identifier for flushing notes and exiting EdgeNote cleanly.
pub const MENU_ID_QUIT: &str = "edgenote.quit";

/// High-level commands pushed from native OS tray menus and global hotkeys into the `iced` loop.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DesktopCommand {
    /// Toggle between collapsed edge pill and expanded floating card.
    Toggle,
    /// Flip docking edge between Left and Right on the active monitor.
    SwitchEdge,
    /// Expand EdgeNote and open the inline Settings overlay.
    OpenSettings,
    /// Flush dirty notes synchronously and exit the application.
    Quit,
}

/// Maps a native tray menu item ID string to a [`DesktopCommand`].
pub fn route_menu_id(id: &str) -> Option<DesktopCommand> {
    match id {
        MENU_ID_TOGGLE => Some(DesktopCommand::Toggle),
        MENU_ID_SWITCH_EDGE => Some(DesktopCommand::SwitchEdge),
        MENU_ID_SETTINGS => Some(DesktopCommand::OpenSettings),
        MENU_ID_QUIT => Some(DesktopCommand::Quit),
        _ => None,
    }
}

/// Maps a global hotkey callback event into a [`DesktopCommand`], ignoring key-up events and
/// unrelated hotkey IDs.
pub fn route_hotkey_event(
    event_id: u32,
    is_pressed: bool,
    toggle_id: u32,
) -> Option<DesktopCommand> {
    if is_pressed && event_id == toggle_id {
        Some(DesktopCommand::Toggle)
    } else {
        None
    }
}

struct CommandBus {
    tx: UnboundedSender<DesktopCommand>,
    rx: Mutex<Option<UnboundedReceiver<DesktopCommand>>>,
}

static COMMAND_BUS: OnceLock<CommandBus> = OnceLock::new();

fn command_bus() -> &'static CommandBus {
    COMMAND_BUS.get_or_init(|| {
        let (tx, rx) = mpsc::unbounded_channel();
        CommandBus {
            tx,
            rx: Mutex::new(Some(rx)),
        }
    })
}

/// Returns a clonable sender into the process-wide event-driven [`DesktopCommand`] bus.
pub fn command_sender() -> UnboundedSender<DesktopCommand> {
    command_bus().tx.clone()
}

fn take_command_receiver() -> Option<UnboundedReceiver<DesktopCommand>> {
    match command_bus().rx.lock() {
        Ok(mut guard) => guard.take(),
        Err(poisoned) => poisoned.into_inner().take(),
    }
}

/// Event-driven `iced` [`Subscription`] that yields [`DesktopCommand`]s emitted by the native
/// tray menu or global hotkey with zero idle polling.
pub fn command_subscription() -> Subscription<DesktopCommand> {
    Subscription::run(command_stream)
}

fn command_stream() -> impl iced::futures::Stream<Item = DesktopCommand> {
    iced::stream::channel(32, async |mut output| {
        if let Some(mut rx) = take_command_receiver() {
            while let Some(cmd) = rx.recv().await {
                if output.send(cmd).await.is_err() {
                    break;
                }
            }
        }
        // Suspend indefinitely if the receiver was already claimed or closed so iced never spins.
        std::future::pending::<()>().await;
    })
}

fn rgba_byte_len(width: u32, height: u32) -> Result<usize, PlatformError> {
    let w = usize::try_from(width)
        .map_err(|_| PlatformError::OperationFailed("PNG width overflow".to_string()))?;
    let h = usize::try_from(height)
        .map_err(|_| PlatformError::OperationFailed("PNG height overflow".to_string()))?;
    w.checked_mul(h)
        .and_then(|pixels| pixels.checked_mul(4))
        .ok_or_else(|| PlatformError::OperationFailed("PNG RGBA buffer size overflow".to_string()))
}

/// Decodes an embedded PNG byte slice into tightly-packed 8-bit RGBA pixels `(rgba, width, height)`.
pub fn decode_png_rgba(bytes: &[u8]) -> Result<(Vec<u8>, u32, u32), PlatformError> {
    let mut decoder = png::Decoder::new(Cursor::new(bytes));
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);

    let mut reader = decoder
        .read_info()
        .map_err(|err| PlatformError::OperationFailed(format!("invalid PNG header: {err}")))?;
    let buf_size = reader.output_buffer_size().ok_or_else(|| {
        PlatformError::OperationFailed("PNG output buffer size overflow".to_string())
    })?;
    let mut raw = vec![0u8; buf_size];
    let info = reader
        .next_frame(&mut raw)
        .map_err(|err| PlatformError::OperationFailed(format!("PNG decode failed: {err}")))?;
    let frame = &raw[..info.buffer_size()];

    let rgba = match info.color_type {
        png::ColorType::Rgba => frame.to_vec(),
        png::ColorType::Rgb => {
            let mut out = Vec::with_capacity(rgba_byte_len(info.width, info.height)?);
            for px in frame.as_chunks::<3>().0 {
                out.extend_from_slice(&[px[0], px[1], px[2], 255]);
            }
            out
        }
        png::ColorType::GrayscaleAlpha => {
            let mut out = Vec::with_capacity(rgba_byte_len(info.width, info.height)?);
            for px in frame.as_chunks::<2>().0 {
                out.extend_from_slice(&[px[0], px[0], px[0], px[1]]);
            }
            out
        }
        png::ColorType::Grayscale => {
            let mut out = Vec::with_capacity(rgba_byte_len(info.width, info.height)?);
            for &g in frame {
                out.extend_from_slice(&[g, g, g, 255]);
            }
            out
        }
        other => {
            return Err(PlatformError::OperationFailed(format!(
                "unsupported PNG color type: {other:?}"
            )));
        }
    };

    Ok((rgba, info.width, info.height))
}

/// Decodes the embedded EdgeNote application icon for `iced::window::Settings::icon`.
pub fn load_window_icon() -> Option<window::Icon> {
    let (rgba, width, height) = decode_png_rgba(APP_ICON_PNG).ok()?;
    window::icon::from_rgba(rgba, width, height).ok()
}

/// Owns live OS tray icon and global hotkey registrations for the lifetime of the desktop runtime.
///
/// Must be constructed on the main UI thread after the native event loop is running (e.g. on
/// `WindowOpened`) and stored inside `DesktopRuntime` so handles are never dropped prematurely.
#[cfg(any(target_os = "windows", target_os = "macos"))]
pub struct DesktopServices {
    _tray_icon: Option<TrayIcon>,
    _hotkey_manager: Option<GlobalHotKeyManager>,
}

#[cfg(any(target_os = "windows", target_os = "macos"))]
impl DesktopServices {
    /// Initializes the OS tray/menu-bar icon and registers the global toggle shortcut
    /// (`Ctrl+Alt+N` on Windows, `Cmd+Option+N` on macOS).
    ///
    /// Partial failures (for example, another application already owning the global hotkey) are
    /// logged cleanly so the remaining service stays active.
    pub fn init() -> Result<Self, PlatformError> {
        let tx = command_sender();
        let tray_icon = match init_tray_icon(tx.clone()) {
            Ok(icon) => Some(icon),
            Err(err) => {
                eprintln!("[EdgeNote] warning: failed to create tray icon: {err}");
                None
            }
        };

        let hotkey_manager = match init_global_hotkey(tx) {
            Ok(mgr) => Some(mgr),
            Err(err) => {
                eprintln!("[EdgeNote] warning: failed to register global hotkey: {err}");
                None
            }
        };

        Ok(Self {
            _tray_icon: tray_icon,
            _hotkey_manager: hotkey_manager,
        })
    }
}

/// No-op service holder on platforms without native tray/hotkey integration (Linux dev preview).
#[cfg(not(any(target_os = "windows", target_os = "macos")))]
#[derive(Debug, Default)]
pub struct DesktopServices;

#[cfg(not(any(target_os = "windows", target_os = "macos")))]
impl DesktopServices {
    /// Initializes desktop services (no-op on the Linux dev fallback).
    pub fn init() -> Result<Self, PlatformError> {
        Ok(Self)
    }
}

#[cfg(any(target_os = "windows", target_os = "macos"))]
fn init_tray_icon(tx: UnboundedSender<DesktopCommand>) -> Result<TrayIcon, PlatformError> {
    let toggle_label = if cfg!(target_os = "macos") {
        "Toggle EdgeNote (⌘⌥N)"
    } else {
        "Toggle EdgeNote (Ctrl+Alt+N)"
    };
    let toggle_item = MenuItem::with_id(MENU_ID_TOGGLE, toggle_label, true, None);
    let switch_edge_item =
        MenuItem::with_id(MENU_ID_SWITCH_EDGE, "Switch Left/Right Edge", true, None);
    let settings_item = MenuItem::with_id(MENU_ID_SETTINGS, "Settings", true, None);
    let separator = PredefinedMenuItem::separator();
    let quit_item = MenuItem::with_id(MENU_ID_QUIT, "Quit", true, None);

    let menu = Menu::with_items(&[
        &toggle_item,
        &switch_edge_item,
        &settings_item,
        &separator,
        &quit_item,
    ])
    .map_err(|err| PlatformError::OperationFailed(format!("tray menu build failed: {err}")))?;

    MenuEvent::set_event_handler(Some(Arc::new(move |event: MenuEvent| {
        if let Some(cmd) = route_menu_id(event.id().as_ref()) {
            let _ = tx.send(cmd);
        }
    })));

    let (rgba, width, height) = decode_png_rgba(TRAY_ICON_PNG)?;
    let icon = TrayNativeIcon::from_rgba(rgba, width, height)
        .map_err(|err| PlatformError::OperationFailed(format!("tray icon RGBA failed: {err}")))?;

    let builder = TrayIconBuilder::new()
        .with_tooltip("EdgeNote")
        .with_menu(Box::new(menu));

    #[cfg(target_os = "macos")]
    let builder = builder.with_icon_templated(icon);

    #[cfg(target_os = "windows")]
    let builder = builder.with_icon(icon).with_guid(EDGENOTE_TRAY_GUID);

    builder
        .build()
        .map_err(|err| PlatformError::OperationFailed(format!("tray icon creation failed: {err}")))
}

#[cfg(any(target_os = "windows", target_os = "macos"))]
fn init_global_hotkey(
    tx: UnboundedSender<DesktopCommand>,
) -> Result<GlobalHotKeyManager, PlatformError> {
    let manager = GlobalHotKeyManager::new().map_err(|err| {
        PlatformError::OperationFailed(format!("global hotkey manager init failed: {err}"))
    })?;

    #[cfg(target_os = "macos")]
    let toggle_mods = Modifiers::META | Modifiers::ALT;
    #[cfg(target_os = "windows")]
    let toggle_mods = Modifiers::CONTROL | Modifiers::ALT;

    let toggle_hotkey = HotKey::new(Some(toggle_mods), Code::KeyN);
    let toggle_id = toggle_hotkey.id();

    manager.register(toggle_hotkey).map_err(|err| {
        PlatformError::OperationFailed(format!("global hotkey registration failed: {err}"))
    })?;

    GlobalHotKeyEvent::set_event_handler(Some(move |event: GlobalHotKeyEvent| {
        let is_pressed = event.state() == HotKeyState::Pressed;
        if let Some(cmd) = route_hotkey_event(event.id(), is_pressed, toggle_id) {
            let _ = tx.send(cmd);
        }
    }));

    Ok(manager)
}

/// Configures OS Launch-at-Login on Windows (`HKCU\...\Run`) and macOS (`~/Library/LaunchAgents`).
#[cfg(any(target_os = "windows", target_os = "macos"))]
pub fn set_autostart_native(enabled: bool) -> Result<(), PlatformError> {
    let exe = std::env::current_exe().map_err(|err| {
        PlatformError::OperationFailed(format!("failed to resolve current executable path: {err}"))
    })?;
    let exe_str = exe.to_str().ok_or_else(|| {
        PlatformError::OperationFailed("current executable path is not valid UTF-8".to_string())
    })?;

    let mut builder = auto_launch::AutoLaunchBuilder::new();
    builder.set_app_name("EdgeNote").set_app_path(exe_str);

    #[cfg(target_os = "windows")]
    builder.set_windows_enable_mode(auto_launch::WindowsEnableMode::CurrentUser);

    #[cfg(target_os = "macos")]
    builder
        .set_macos_launch_mode(auto_launch::MacOSLaunchMode::LaunchAgent)
        .set_bundle_identifiers(&[crate::platform::SINGLE_INSTANCE_ID]);

    let auto = builder.build().map_err(|err| {
        PlatformError::OperationFailed(format!("failed to build AutoLaunch config: {err}"))
    })?;

    if enabled {
        auto.enable().map_err(|err| {
            PlatformError::OperationFailed(format!("failed to enable autostart: {err}"))
        })
    } else {
        if !auto.is_enabled().unwrap_or(false) {
            return Ok(());
        }
        auto.disable().map_err(|err| {
            PlatformError::OperationFailed(format!("failed to disable autostart: {err}"))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn route_menu_id_maps_all_known_items_and_ignores_unknown() {
        assert_eq!(route_menu_id(MENU_ID_TOGGLE), Some(DesktopCommand::Toggle));
        assert_eq!(
            route_menu_id(MENU_ID_SWITCH_EDGE),
            Some(DesktopCommand::SwitchEdge)
        );
        assert_eq!(
            route_menu_id(MENU_ID_SETTINGS),
            Some(DesktopCommand::OpenSettings)
        );
        assert_eq!(route_menu_id(MENU_ID_QUIT), Some(DesktopCommand::Quit));
        assert_eq!(route_menu_id("unknown.item"), None);
    }

    #[test]
    fn route_hotkey_event_triggers_only_on_matching_pressed_event() {
        assert_eq!(
            route_hotkey_event(42, true, 42),
            Some(DesktopCommand::Toggle)
        );
        assert_eq!(route_hotkey_event(42, false, 42), None);
        assert_eq!(route_hotkey_event(99, true, 42), None);
    }

    #[test]
    fn embedded_tray_and_app_icons_decode_to_expected_rgba_dimensions() {
        let (tray_rgba, tw, th) = decode_png_rgba(TRAY_ICON_PNG).expect("decode tray.png");
        assert_eq!((tw, th), (32, 32));
        assert_eq!(tray_rgba.len(), (32 * 32 * 4) as usize);
        assert!(tray_rgba.as_chunks::<4>().0.iter().any(|px| px[3] == 255));

        let (app_rgba, aw, ah) = decode_png_rgba(APP_ICON_PNG).expect("decode icon.png");
        assert_eq!((aw, ah), (512, 512));
        assert_eq!(app_rgba.len(), (512 * 512 * 4) as usize);

        assert!(load_window_icon().is_some());
    }

    #[test]
    fn decode_png_rgba_rejects_corrupt_bytes() {
        assert!(decode_png_rgba(b"not a png").is_err());
    }

    #[test]
    fn rgba_byte_len_handles_valid_dimensions_and_overflow() {
        assert_eq!(rgba_byte_len(32, 32), Ok(32 * 32 * 4));
        assert_eq!(rgba_byte_len(512, 512), Ok(512 * 512 * 4));
        #[cfg(target_pointer_width = "32")]
        assert!(rgba_byte_len(u32::MAX, 2).is_err());
        #[cfg(target_pointer_width = "64")]
        assert_eq!(rgba_byte_len(u32::MAX, 1), Ok((u32::MAX as usize) * 4));
    }

    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    #[test]
    fn desktop_services_init_succeeds_on_fallback_host() {
        let _services = DesktopServices::init().expect("DesktopServices::init");
    }
}
