//! EdgeNote Desktop (`edgenote`) — `iced 0.14` (`tiny-skia`) application entrypoint.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use edgenote_core::layout::{DockEdge, Rect, PILL_WINDOW_HEIGHT, PILL_WINDOW_WIDTH};
use edgenote_core::settings::ThemePreference;
use edgenote_core::storage::FileStore;
use edgenote_desktop::platform::{self, DesktopCommand, DesktopServices};
use edgenote_desktop::state::{
    compute_pill_window_rect, EdgeNoteApp, Message, PillReleaseOutcome, ViewMode, DEFAULT_MONITOR,
    SAVE_DEBOUNCE_MS,
};
use edgenote_desktop::theme::detect_system_is_dark;
use edgenote_desktop::ui;
use iced::widget::operation;
use iced::{
    event, keyboard, mouse, window, Color, Element, Event, Point, Size, Subscription, Task, Theme,
};
use single_instance::SingleInstance;
use std::time::Duration;

/// Duration in milliseconds that transient "Copied" feedback stays visible in the card header.
const COPY_FEEDBACK_MS: u64 = 1200;

/// Top-level `iced` runtime state wrapping the pure [`EdgeNoteApp`] state machine.
struct DesktopRuntime {
    app: EdgeNoteApp,
    window_id: Option<window::Id>,
    window_pos: Point,
    last_cursor_local: Point,
    copy_feedback_rev: u64,
    last_applied_rect: Option<Rect>,
    native_chrome_applied: bool,
    monitor_size_queried: bool,
    has_os_monitors: bool,
    services: Option<DesktopServices>,
}

impl Drop for DesktopRuntime {
    fn drop(&mut self) {
        if self.app.is_dirty() {
            let _ = self.app.flush_now();
        }
    }
}

impl DesktopRuntime {
    fn from_store(store: FileStore) -> Self {
        let queried = platform::query_monitors();
        let has_os_monitors = !queried.is_empty();
        let monitors = platform::resolve_monitors(queried, None);
        let system_is_dark = detect_system_is_dark();

        let app = EdgeNoteApp::with_monitors(store, monitors, system_is_dark);
        let initial_rect = app.current_window_rect();

        Self {
            app,
            window_id: None,
            window_pos: Point::new(initial_rect.x as f32, initial_rect.y as f32),
            last_cursor_local: Point::new(
                PILL_WINDOW_WIDTH as f32 / 2.0,
                PILL_WINDOW_HEIGHT as f32 / 2.0,
            ),
            copy_feedback_rev: 0,
            last_applied_rect: None,
            native_chrome_applied: false,
            monitor_size_queried: false,
            has_os_monitors,
            services: None,
        }
    }

    fn boot() -> (Self, Task<Message>) {
        let store = open_file_store();
        let runtime = Self::from_store(store);

        let init_task = window::oldest().then(|maybe_id| match maybe_id {
            Some(id) => Task::done(Message::WindowOpened { id, position: None }),
            None => Task::none(),
        });

        (runtime, init_task)
    }

    fn theme(&self) -> Theme {
        self.app.palette().iced_theme()
    }

    fn style(&self, _theme: &Theme) -> iced::theme::Style {
        iced::theme::Style {
            background_color: Color::TRANSPARENT,
            text_color: self.app.palette().editor_text,
        }
    }

    fn view(&self) -> Element<'_, Message> {
        ui::view(&self.app)
    }

    fn subscription(&self) -> Subscription<Message> {
        let runtime_events = event::listen_with(map_runtime_event);
        let theme_events = iced::system::theme_changes().map(Message::SystemThemeMode);
        let desktop_commands = platform::command_subscription().map(Message::DesktopCommand);
        Subscription::batch([runtime_events, theme_events, desktop_commands])
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::WindowOpened { id, position } => {
                self.window_id = Some(id);
                if let Some(pos) = position {
                    if self.last_applied_rect.is_none() {
                        self.window_pos = pos;
                    }
                }

                let mut tasks = Vec::new();

                if !self.native_chrome_applied {
                    self.native_chrome_applied = true;
                    tasks.push(window::run(id, |w| {
                        match w.window_handle() {
                            Ok(handle) => {
                                if let Err(err) = platform::apply_native_window_chrome(handle) {
                                    eprintln!("[EdgeNote] warning: {err}");
                                }
                            }
                            Err(err) => {
                                eprintln!(
                                    "[EdgeNote] warning: failed to obtain window handle: {err}"
                                );
                            }
                        }
                        Message::NativeChromeApplied
                    }));
                }

                if self.services.is_none() {
                    match DesktopServices::init() {
                        Ok(services) => self.services = Some(services),
                        Err(err) => {
                            eprintln!("[EdgeNote] warning: desktop services init failed: {err}");
                        }
                    }
                }

                if !self.has_os_monitors && !self.monitor_size_queried {
                    self.monitor_size_queried = true;
                    tasks.push(window::monitor_size(id).map(Message::MonitorSizeDetected));
                }

                tasks.push(self.sync_window_task(false));
                Task::batch(tasks)
            }

            Message::WindowMoved(pos) => {
                self.window_pos = pos;
                Task::none()
            }

            Message::WindowFocused => {
                self.refresh_auto_theme();
                Task::none()
            }

            Message::WindowUnfocused => {
                if self.app.on_unfocused() {
                    self.sync_window_task(false)
                } else {
                    Task::none()
                }
            }

            Message::WindowCloseRequested(id) => {
                let _ = self.app.flush_now();
                window::close(id)
            }

            Message::MonitorSizeDetected(maybe_size) => {
                if !self.has_os_monitors {
                    let monitors = platform::resolve_monitors(Vec::new(), maybe_size);
                    self.app.set_monitors(monitors);
                    return self.sync_window_task(false);
                }
                Task::none()
            }

            Message::SystemThemeMode(mode) => {
                match mode {
                    iced::theme::Mode::Dark => self.app.set_system_is_dark(true),
                    iced::theme::Mode::Light => self.app.set_system_is_dark(false),
                    iced::theme::Mode::None => {}
                }
                Task::none()
            }

            Message::NativeChromeApplied => Task::none(),

            Message::DesktopCommand(command) => match command {
                DesktopCommand::Toggle => {
                    self.app.toggle_expanded();
                    if self.app.view_mode() == ViewMode::Expanded {
                        self.refresh_auto_theme();
                        Task::batch([self.sync_window_task(true), focus_editor()])
                    } else {
                        self.sync_window_task(false)
                    }
                }
                DesktopCommand::SwitchEdge => {
                    let next_edge = match self.app.settings().edge {
                        DockEdge::Left => DockEdge::Right,
                        DockEdge::Right => DockEdge::Left,
                    };
                    self.app.set_edge(next_edge);
                    self.sync_window_task(false)
                }
                DesktopCommand::OpenSettings => {
                    self.refresh_auto_theme();
                    self.app.open_settings();
                    self.sync_window_task(true)
                }
                DesktopCommand::Quit => {
                    let _ = self.app.flush_now();
                    iced::exit()
                }
            },

            Message::PillHoverChanged(hovered) => {
                self.app.set_pill_hovered(hovered);
                Task::none()
            }

            Message::PillPress => {
                let screen = self.cursor_screen_point();
                self.app.handle_pill_press(screen.x, screen.y);
                Task::none()
            }

            Message::CursorMoved(local) => {
                self.last_cursor_local = local;
                if self.app.drag_state().is_some() {
                    let screen = self.cursor_screen_point();
                    if self.app.handle_pill_move(screen.x, screen.y) {
                        return self.sync_window_task(false);
                    }
                }
                Task::none()
            }

            Message::MouseLeftReleased => {
                if self.app.drag_state().is_none() {
                    return Task::none();
                }
                let screen = self.cursor_screen_point();
                match self.app.handle_pill_release(screen.x, screen.y) {
                    PillReleaseOutcome::Ignored => Task::none(),
                    PillReleaseOutcome::Expanded => {
                        self.refresh_auto_theme();
                        Task::batch([self.sync_window_task(true), focus_editor()])
                    }
                    PillReleaseOutcome::Snapped(_) => self.sync_window_task(false),
                }
            }

            Message::TogglePin => {
                self.app.toggle_pin();
                Task::none()
            }

            Message::CopyAll => {
                let content = self.app.active_note().content.clone();
                self.app.set_copy_feedback(true);
                self.copy_feedback_rev = self.copy_feedback_rev.wrapping_add(1);
                let rev = self.copy_feedback_rev;

                Task::batch([
                    iced::clipboard::write(content),
                    Task::perform(
                        async move {
                            tokio::time::sleep(Duration::from_millis(COPY_FEEDBACK_MS)).await;
                            rev
                        },
                        Message::ClearCopyFeedback,
                    ),
                ])
            }

            Message::ClearCopyFeedback(rev) => {
                if rev == self.copy_feedback_rev {
                    self.app.set_copy_feedback(false);
                }
                Task::none()
            }

            Message::ToggleSettings => {
                self.app.toggle_settings();
                let mut tasks = vec![self.sync_window_task(false)];
                if self.app.view_mode() == ViewMode::Expanded {
                    tasks.push(focus_editor());
                }
                Task::batch(tasks)
            }

            Message::CloseSettings => {
                self.app.close_settings();
                Task::batch([self.sync_window_task(false), focus_editor()])
            }

            Message::Collapse => {
                self.app.collapse();
                self.sync_window_task(false)
            }

            Message::ToggleExpanded => {
                self.app.toggle_expanded();
                if self.app.view_mode() == ViewMode::Expanded {
                    self.refresh_auto_theme();
                    Task::batch([self.sync_window_task(true), focus_editor()])
                } else {
                    self.sync_window_task(false)
                }
            }

            Message::SelectTab(id) => {
                if self.app.select_tab(&id) {
                    let mut tasks = vec![self.sync_window_task(false), focus_editor()];
                    if self.app.is_dirty() {
                        tasks.push(schedule_debounce_save(self.app.save_revision()));
                    }
                    Task::batch(tasks)
                } else {
                    Task::none()
                }
            }

            Message::SelectTabIndex(idx) => {
                if !matches!(
                    self.app.view_mode(),
                    ViewMode::Expanded | ViewMode::Settings
                ) {
                    return Task::none();
                }
                if self.app.select_tab_by_index(idx) {
                    let mut tasks = vec![self.sync_window_task(false), focus_editor()];
                    if self.app.is_dirty() {
                        tasks.push(schedule_debounce_save(self.app.save_revision()));
                    }
                    Task::batch(tasks)
                } else {
                    Task::none()
                }
            }

            Message::AddTab => {
                if !matches!(
                    self.app.view_mode(),
                    ViewMode::Expanded | ViewMode::Settings
                ) {
                    return Task::none();
                }
                if self.app.add_tab().is_some() {
                    let rev = self.app.save_revision();
                    Task::batch([
                        self.sync_window_task(false),
                        focus_editor(),
                        schedule_debounce_save(rev),
                    ])
                } else {
                    Task::none()
                }
            }

            Message::DeleteTab(id) => {
                if self.app.delete_tab(&id) {
                    Task::batch([self.sync_window_task(false), focus_editor()])
                } else {
                    Task::none()
                }
            }

            Message::DeleteActiveTab => {
                if !matches!(
                    self.app.view_mode(),
                    ViewMode::Expanded | ViewMode::Settings
                ) {
                    return Task::none();
                }
                if self.app.delete_active_tab() {
                    Task::batch([self.sync_window_task(false), focus_editor()])
                } else {
                    Task::none()
                }
            }

            Message::EditorAction(action) => {
                if self.app.apply_editor_action(action) {
                    let rev = self.app.save_revision();
                    Task::batch([self.sync_window_task(false), schedule_debounce_save(rev)])
                } else {
                    Task::none()
                }
            }

            Message::InsertIndent => {
                if self.app.view_mode() != ViewMode::Expanded {
                    return Task::none();
                }
                if self.app.insert_indent() {
                    let rev = self.app.save_revision();
                    Task::batch([self.sync_window_task(false), schedule_debounce_save(rev)])
                } else {
                    Task::none()
                }
            }

            Message::Undo => {
                if self.app.view_mode() != ViewMode::Expanded {
                    return Task::none();
                }
                if self.app.undo() {
                    let rev = self.app.save_revision();
                    Task::batch([self.sync_window_task(false), schedule_debounce_save(rev)])
                } else {
                    Task::none()
                }
            }

            Message::Redo => {
                if self.app.view_mode() != ViewMode::Expanded {
                    return Task::none();
                }
                if self.app.redo() {
                    let rev = self.app.save_revision();
                    Task::batch([self.sync_window_task(false), schedule_debounce_save(rev)])
                } else {
                    Task::none()
                }
            }

            Message::DebounceFlush(rev) => {
                let _ = self.app.flush_if_revision(rev);
                Task::none()
            }

            Message::EscapePressed => {
                let before = self.app.view_mode();
                self.app.on_escape();
                let after = self.app.view_mode();
                if before != after {
                    let mut tasks = vec![self.sync_window_task(false)];
                    if after == ViewMode::Expanded {
                        tasks.push(focus_editor());
                    }
                    Task::batch(tasks)
                } else {
                    Task::none()
                }
            }

            Message::SetEdge(edge) => {
                self.app.set_edge(edge);
                self.sync_window_task(false)
            }

            Message::AdjustCardWidth(delta) => {
                let next = self.app.settings().card_width.saturating_add(delta);
                self.app.set_card_width(next);
                self.sync_window_task(false)
            }

            Message::AdjustTopOffset(delta) => {
                let next = self.app.settings().top_offset_percent.saturating_add(delta);
                self.app.set_top_offset_percent(next);
                self.sync_window_task(false)
            }

            Message::AdjustMaxHeight(delta) => {
                let next = self.app.settings().max_height_percent.saturating_add(delta);
                self.app.set_max_height_percent(next);
                self.sync_window_task(false)
            }

            Message::AdjustFontSize(delta) => {
                let next = self.app.settings().font_size.saturating_add(delta);
                self.app.set_font_size(next);
                self.sync_window_task(false)
            }

            Message::SetThemePreference(pref) => {
                self.app.set_theme_preference(pref);
                if pref == ThemePreference::Auto {
                    self.app.set_system_is_dark(detect_system_is_dark());
                }
                Task::none()
            }

            Message::SetAutostart(enabled) => {
                self.apply_autostart_with(enabled, platform::set_autostart);
                Task::none()
            }
        }
    }

    fn apply_autostart_with(
        &mut self,
        enabled: bool,
        setter: impl FnOnce(bool) -> Result<(), platform::PlatformError>,
    ) {
        match setter(enabled) {
            Ok(()) => self.app.set_autostart(enabled),
            Err(err) => {
                eprintln!("[EdgeNote] warning: failed to update autostart: {err}");
            }
        }
    }

    fn cursor_screen_point(&self) -> Point {
        Point::new(
            self.window_pos.x + self.last_cursor_local.x,
            self.window_pos.y + self.last_cursor_local.y,
        )
    }

    fn refresh_auto_theme(&mut self) {
        if self.app.settings().theme == ThemePreference::Auto {
            self.app.set_system_is_dark(detect_system_is_dark());
        }
    }

    fn sync_window_task(&mut self, gain_focus: bool) -> Task<Message> {
        let rect = self.app.current_window_rect();
        let (size_changed, pos_changed) = window_rect_diff(self.last_applied_rect, rect);
        if !size_changed && !pos_changed && !gain_focus {
            return Task::none();
        }
        self.last_applied_rect = Some(rect);
        if self.app.view_mode() != ViewMode::Dragging {
            self.window_pos = Point::new(rect.x as f32, rect.y as f32);
        }

        let size = Size::new(rect.width as f32, rect.height as f32);
        let pos = Point::new(rect.x as f32, rect.y as f32);

        let apply_to = move |id: window::Id| {
            let mut tasks = Vec::new();
            if size_changed {
                tasks.push(window::resize(id, size));
            }
            if pos_changed {
                tasks.push(window::move_to(id, pos));
            }
            if gain_focus {
                tasks.push(window::gain_focus(id));
            }
            Task::batch(tasks)
        };

        if let Some(id) = self.window_id {
            apply_to(id)
        } else {
            window::oldest().then(move |maybe_id| match maybe_id {
                Some(id) => apply_to(id),
                None => Task::none(),
            })
        }
    }
}

fn window_rect_diff(prev: Option<Rect>, next: Rect) -> (bool, bool) {
    match prev {
        Some(p) => (
            p.width != next.width || p.height != next.height,
            p.x != next.x || p.y != next.y,
        ),
        None => (true, true),
    }
}

fn map_runtime_event(
    event: Event,
    status: event::Status,
    window_id: window::Id,
) -> Option<Message> {
    match event {
        Event::Window(window::Event::Opened { position, .. }) => Some(Message::WindowOpened {
            id: window_id,
            position,
        }),
        Event::Window(window::Event::Moved(pos)) => Some(Message::WindowMoved(pos)),
        Event::Window(window::Event::Focused) => Some(Message::WindowFocused),
        Event::Window(window::Event::Unfocused) => Some(Message::WindowUnfocused),
        Event::Window(window::Event::CloseRequested) => {
            Some(Message::WindowCloseRequested(window_id))
        }
        Event::Mouse(mouse::Event::CursorMoved { position }) => {
            Some(Message::CursorMoved(position))
        }
        Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
            Some(Message::MouseLeftReleased)
        }
        Event::Keyboard(keyboard::Event::KeyPressed {
            key,
            physical_key,
            modifiers,
            ..
        }) if status == event::Status::Ignored => {
            ui::map_shortcut(&key, physical_key, modifiers, false)
        }
        _ => None,
    }
}

fn schedule_debounce_save(rev: u64) -> Task<Message> {
    Task::perform(
        async move {
            tokio::time::sleep(Duration::from_millis(SAVE_DEBOUNCE_MS)).await;
            rev
        },
        Message::DebounceFlush,
    )
}

fn focus_editor() -> Task<Message> {
    operation::focus(ui::card::editor_widget_id())
}

fn open_file_store() -> FileStore {
    match FileStore::default_location() {
        Ok(store) => store,
        Err(err) => {
            eprintln!(
                "[EdgeNote] warning: failed to open default data dir ({err}); using temp fallback"
            );
            let fallback =
                std::env::temp_dir().join(format!("edgenote-fallback-{}", std::process::id()));
            FileStore::new(&fallback).expect("create fallback FileStore in temp dir")
        }
    }
}

fn initial_window_settings() -> window::Settings {
    let store = open_file_store();
    let settings = store.load_settings();
    let monitors = platform::resolve_monitors(platform::query_monitors(), None);
    let primary = monitors.first().copied().unwrap_or(DEFAULT_MONITOR);
    let rect = compute_pill_window_rect(primary, settings.top_offset_percent, settings.edge);

    window::Settings {
        size: Size::new(rect.width as f32, rect.height as f32),
        position: window::Position::Specific(Point::new(rect.x as f32, rect.y as f32)),
        decorations: false,
        transparent: true,
        resizable: false,
        level: window::Level::AlwaysOnTop,
        icon: platform::load_window_icon(),
        exit_on_close_request: false,
        ..window::Settings::default()
    }
}

fn main() -> iced::Result {
    let lock_name = platform::single_instance_lock_name();
    let _instance = match SingleInstance::new(&lock_name) {
        Ok(instance) => {
            if !instance.is_single() {
                eprintln!("[EdgeNote] another instance is already running; exiting.");
                return Ok(());
            }
            Some(instance)
        }
        Err(err) => {
            eprintln!("[EdgeNote] warning: single-instance guard unavailable: {err}");
            None
        }
    };

    if let Err(err) = platform::init_platform_app() {
        eprintln!("[EdgeNote] warning: {err}");
    }

    iced::application(
        DesktopRuntime::boot,
        DesktopRuntime::update,
        DesktopRuntime::view,
    )
    .title("EdgeNote")
    .theme(DesktopRuntime::theme)
    .style(DesktopRuntime::style)
    .subscription(DesktopRuntime::subscription)
    .window(initial_window_settings())
    .run()
}

#[cfg(test)]
mod tests {
    use super::*;
    use iced::widget::text_editor;
    use std::fs;
    use std::path::{Path, PathBuf};
    use uuid::Uuid;

    struct TestDir(PathBuf);

    impl TestDir {
        fn new() -> Self {
            let path = std::env::temp_dir().join(format!("edgenote-main-test-{}", Uuid::new_v4()));
            fs::create_dir_all(&path).expect("create temp test dir");
            Self(path)
        }

        fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for TestDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn test_runtime(dir: &TestDir) -> DesktopRuntime {
        let store = FileStore::new(dir.path()).expect("create FileStore");
        DesktopRuntime::from_store(store)
    }

    #[test]
    fn pill_click_and_drag_use_screen_coordinates_and_update_window_rect() {
        let dir = TestDir::new();
        let mut rt = test_runtime(&dir);
        assert_eq!(rt.app.view_mode(), ViewMode::Collapsed);

        // Quick click (< 4 px) expands the card
        let _ = rt.update(Message::CursorMoved(Point::new(20.0, 38.0)));
        let _ = rt.update(Message::PillPress);
        let _ = rt.update(Message::CursorMoved(Point::new(18.0, 38.0)));
        let _ = rt.update(Message::MouseLeftReleased);
        assert_eq!(rt.app.view_mode(), ViewMode::Expanded);
        assert_eq!(rt.last_applied_rect, Some(rt.app.card_rect()));

        // Collapse back to pill
        let _ = rt.update(Message::Collapse);
        assert_eq!(rt.app.view_mode(), ViewMode::Collapsed);
        assert_eq!(rt.last_applied_rect, Some(rt.app.pill_window_rect()));

        // Drag far left snaps to Left edge
        let _ = rt.update(Message::WindowMoved(Point::new(1892.0, 102.0)));
        let _ = rt.update(Message::CursorMoved(Point::new(20.0, 38.0)));
        let _ = rt.update(Message::PillPress);
        let _ = rt.update(Message::CursorMoved(Point::new(-1800.0, 400.0)));
        assert_eq!(rt.app.view_mode(), ViewMode::Dragging);
        let _ = rt.update(Message::MouseLeftReleased);
        assert_eq!(rt.app.view_mode(), ViewMode::Collapsed);
        assert_eq!(rt.app.settings().edge, DockEdge::Left);
    }

    #[test]
    fn close_requested_and_drop_flush_dirty_notes_synchronously() {
        let dir = TestDir::new();
        let store = FileStore::new(dir.path()).expect("create FileStore");
        {
            let mut rt = DesktopRuntime::from_store(store.clone());
            let _ = rt.update(Message::ToggleExpanded);
            let _ = rt.update(Message::EditorAction(text_editor::Action::Edit(
                text_editor::Edit::Insert('X'),
            )));
            assert!(rt.app.is_dirty());
            // Drop triggers synchronous flush
        }
        assert_eq!(store.load_notes().active_note().content, "X");

        // Explicit WindowCloseRequested flushes immediately as well
        let mut rt2 = DesktopRuntime::from_store(store.clone());
        let _ = rt2.update(Message::ToggleExpanded);
        let _ = rt2.update(Message::EditorAction(text_editor::Action::Edit(
            text_editor::Edit::Insert('Y'),
        )));
        assert!(rt2.app.is_dirty());
        let _ = rt2.update(Message::WindowCloseRequested(window::Id::unique()));
        assert!(!rt2.app.is_dirty());
        assert_eq!(store.load_notes().active_note().content, "YX");
    }

    #[test]
    fn copy_feedback_clears_only_on_matching_revision_and_style_is_transparent() {
        let dir = TestDir::new();
        let mut rt = test_runtime(&dir);
        assert_eq!(rt.style(&Theme::Dark).background_color, Color::TRANSPARENT);

        let _ = rt.update(Message::CopyAll);
        assert!(rt.app.copy_feedback());
        let first_rev = rt.copy_feedback_rev;

        // Second copy advances revision; stale timer clear is ignored
        let _ = rt.update(Message::CopyAll);
        let _ = rt.update(Message::ClearCopyFeedback(first_rev));
        assert!(rt.app.copy_feedback());

        let _ = rt.update(Message::ClearCopyFeedback(rt.copy_feedback_rev));
        assert!(!rt.app.copy_feedback());
    }

    #[test]
    fn settings_messages_and_shortcuts_update_state_and_guard_collapsed_mode() {
        let dir = TestDir::new();
        let mut rt = test_runtime(&dir);

        // Tab shortcuts are ignored while Collapsed
        let _ = rt.update(Message::AddTab);
        assert_eq!(rt.app.notes().notes.len(), 1);

        // Expand then add/switch/delete tabs and adjust settings
        let _ = rt.update(Message::ToggleExpanded);
        let _ = rt.update(Message::AddTab);
        assert_eq!(rt.app.notes().notes.len(), 2);

        let _ = rt.update(Message::SelectTabIndex(0));
        assert_eq!(rt.app.active_note().id, "note-1");

        let _ = rt.update(Message::ToggleSettings);
        assert_eq!(rt.app.view_mode(), ViewMode::Settings);

        let _ = rt.update(Message::AdjustCardWidth(20));
        assert_eq!(rt.app.settings().card_width, 340);
        let _ = rt.update(Message::AdjustTopOffset(4));
        assert_eq!(rt.app.settings().top_offset_percent, 14);
        let _ = rt.update(Message::AdjustMaxHeight(5));
        assert_eq!(rt.app.settings().max_height_percent, 65);
        let _ = rt.update(Message::AdjustFontSize(1));
        assert_eq!(rt.app.settings().font_size, 14);
        let _ = rt.update(Message::SetThemePreference(ThemePreference::Light));
        assert_eq!(rt.theme(), Theme::Light);
        rt.apply_autostart_with(true, |_| Ok(()));
        assert!(rt.app.settings().autostart);

        // Extreme deltas saturate cleanly without arithmetic overflow
        let _ = rt.update(Message::AdjustCardWidth(i32::MAX));
        assert_eq!(
            rt.app.settings().card_width,
            edgenote_core::settings::MAX_CARD_WIDTH
        );
        let _ = rt.update(Message::AdjustTopOffset(i32::MIN));
        assert_eq!(
            rt.app.settings().top_offset_percent,
            edgenote_core::layout::MIN_TOP_OFFSET_PERCENT
        );
        let _ = rt.update(Message::AdjustMaxHeight(i32::MAX));
        assert_eq!(
            rt.app.settings().max_height_percent,
            edgenote_core::settings::MAX_MAX_HEIGHT_PERCENT
        );
        let _ = rt.update(Message::AdjustFontSize(i32::MIN));
        assert_eq!(
            rt.app.settings().font_size,
            edgenote_core::settings::MIN_FONT_SIZE
        );

        // Escape exits Settings -> Expanded, then collapses
        let _ = rt.update(Message::EscapePressed);
        assert_eq!(rt.app.view_mode(), ViewMode::Expanded);
        let _ = rt.update(Message::EscapePressed);
        assert_eq!(rt.app.view_mode(), ViewMode::Collapsed);
    }

    #[test]
    fn map_runtime_event_routes_window_mouse_and_ignored_keyboard_events() {
        let wid = window::Id::unique();
        assert!(matches!(
            map_runtime_event(
                Event::Window(window::Event::Unfocused),
                event::Status::Ignored,
                wid
            ),
            Some(Message::WindowUnfocused)
        ));
        assert!(matches!(
            map_runtime_event(
                Event::Window(window::Event::CloseRequested),
                event::Status::Ignored,
                wid
            ),
            Some(Message::WindowCloseRequested(id)) if id == wid
        ));
        assert!(matches!(
            map_runtime_event(
                Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
                event::Status::Ignored,
                wid
            ),
            Some(Message::MouseLeftReleased)
        ));
        // Captured keyboard event is NOT double-dispatched
        assert!(map_runtime_event(
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: keyboard::Key::Named(keyboard::key::Named::Escape),
                modified_key: keyboard::Key::Named(keyboard::key::Named::Escape),
                physical_key: keyboard::key::Physical::Code(keyboard::key::Code::Escape),
                location: keyboard::Location::Standard,
                modifiers: keyboard::Modifiers::empty(),
                text: None,
                repeat: false,
            }),
            event::Status::Captured,
            wid,
        )
        .is_none());
        // Ignored keyboard event IS dispatched
        assert!(matches!(
            map_runtime_event(
                Event::Keyboard(keyboard::Event::KeyPressed {
                    key: keyboard::Key::Named(keyboard::key::Named::Escape),
                    modified_key: keyboard::Key::Named(keyboard::key::Named::Escape),
                    physical_key: keyboard::key::Physical::Code(keyboard::key::Code::Escape),
                    location: keyboard::Location::Standard,
                    modifiers: keyboard::Modifiers::empty(),
                    text: None,
                    repeat: false,
                }),
                event::Status::Ignored,
                wid,
            ),
            Some(Message::EscapePressed)
        ));
    }

    #[test]
    fn undo_and_redo_are_no_ops_while_settings_is_open() {
        let dir = TestDir::new();
        let mut rt = test_runtime(&dir);

        // Expand and create two undoable snapshots, then step back once so both undo & redo exist
        let _ = rt.update(Message::ToggleExpanded);
        assert!(rt.app.set_active_content("first"));
        assert!(rt.app.set_active_content("second"));
        assert!(rt.app.set_active_content("third"));
        let _ = rt.update(Message::Undo);
        assert_eq!(rt.app.active_note().content, "second");
        assert!(rt.app.can_undo());
        assert!(rt.app.can_redo());

        // Open Settings -> Undo and Redo must not mutate hidden note content
        let _ = rt.update(Message::ToggleSettings);
        assert_eq!(rt.app.view_mode(), ViewMode::Settings);
        let rev_before = rt.app.save_revision();

        let _ = rt.update(Message::Undo);
        assert_eq!(rt.app.active_note().content, "second");
        assert_eq!(rt.app.save_revision(), rev_before);

        let _ = rt.update(Message::Redo);
        assert_eq!(rt.app.active_note().content, "second");
        assert_eq!(rt.app.save_revision(), rev_before);

        // Close Settings -> Undo and Redo resume working normally
        let _ = rt.update(Message::CloseSettings);
        assert_eq!(rt.app.view_mode(), ViewMode::Expanded);
        let _ = rt.update(Message::Undo);
        assert_eq!(rt.app.active_note().content, "first");
        let _ = rt.update(Message::Redo);
        assert_eq!(rt.app.active_note().content, "second");
    }

    #[test]
    fn autostart_persists_only_when_platform_call_succeeds() {
        let dir = TestDir::new();
        let mut rt = test_runtime(&dir);
        assert!(!rt.app.settings().autostart);

        // Simulated OS failure must NOT mutate settings or settings.json
        rt.apply_autostart_with(true, |_| {
            Err(platform::PlatformError::OperationFailed(
                "permission denied".to_string(),
            ))
        });
        assert!(!rt.app.settings().autostart);
        assert!(!rt.app.store().load_settings().autostart);

        // Simulated OS success persists settings.autostart = true
        rt.apply_autostart_with(true, |_| Ok(()));
        assert!(rt.app.settings().autostart);
        assert!(rt.app.store().load_settings().autostart);
    }

    #[test]
    fn window_rect_diff_separates_size_and_position_changes_and_unfocus_cancels_drag() {
        let pill_a = Rect {
            x: 1892,
            y: 102,
            width: PILL_WINDOW_WIDTH,
            height: PILL_WINDOW_HEIGHT,
        };
        let pill_b = Rect {
            x: 1500,
            y: 240,
            width: PILL_WINDOW_WIDTH,
            height: PILL_WINDOW_HEIGHT,
        };
        let card = Rect {
            x: 1556,
            y: 108,
            width: 354,
            height: 200,
        };

        assert_eq!(window_rect_diff(None, pill_a), (true, true));
        assert_eq!(window_rect_diff(Some(pill_a), pill_a), (false, false));
        // Dragging only changes position -> no redundant resize
        assert_eq!(window_rect_diff(Some(pill_a), pill_b), (false, true));
        // Expanding changes both size and position
        assert_eq!(window_rect_diff(Some(pill_a), card), (true, true));

        // Focus loss mid-drag cancels drag and restores pill window rect
        let dir = TestDir::new();
        let mut rt = test_runtime(&dir);
        let _ = rt.update(Message::WindowMoved(Point::new(1892.0, 102.0)));
        let _ = rt.update(Message::CursorMoved(Point::new(20.0, 38.0)));
        let _ = rt.update(Message::PillPress);
        let _ = rt.update(Message::CursorMoved(Point::new(-200.0, 120.0)));
        assert_eq!(rt.app.view_mode(), ViewMode::Dragging);

        let _ = rt.update(Message::WindowUnfocused);
        assert_eq!(rt.app.view_mode(), ViewMode::Collapsed);
        assert!(rt.app.drag_state().is_none());
        assert_eq!(rt.last_applied_rect, Some(rt.app.pill_window_rect()));
    }

    #[test]
    fn desktop_commands_toggle_switch_edge_open_settings_and_flush_on_quit() {
        let dir = TestDir::new();
        let store = FileStore::new(dir.path()).expect("create FileStore");
        let mut rt = DesktopRuntime::from_store(store.clone());
        assert_eq!(rt.app.view_mode(), ViewMode::Collapsed);
        assert_eq!(rt.app.settings().edge, DockEdge::Right);

        // Toggle expands from Collapsed
        let _ = rt.update(Message::DesktopCommand(DesktopCommand::Toggle));
        assert_eq!(rt.app.view_mode(), ViewMode::Expanded);

        // SwitchEdge flips Right -> Left -> Right and persists
        let _ = rt.update(Message::DesktopCommand(DesktopCommand::SwitchEdge));
        assert_eq!(rt.app.settings().edge, DockEdge::Left);
        assert_eq!(store.load_settings().edge, DockEdge::Left);
        let _ = rt.update(Message::DesktopCommand(DesktopCommand::SwitchEdge));
        assert_eq!(rt.app.settings().edge, DockEdge::Right);

        // Toggle collapses back to pill
        let _ = rt.update(Message::DesktopCommand(DesktopCommand::Toggle));
        assert_eq!(rt.app.view_mode(), ViewMode::Collapsed);

        // OpenSettings jumps directly to Settings even when Collapsed
        let _ = rt.update(Message::DesktopCommand(DesktopCommand::OpenSettings));
        assert_eq!(rt.app.view_mode(), ViewMode::Settings);

        // Quit synchronously flushes dirty note edits before exiting
        let _ = rt.update(Message::CloseSettings);
        let _ = rt.update(Message::EditorAction(text_editor::Action::Edit(
            text_editor::Edit::Insert('Q'),
        )));
        assert!(rt.app.is_dirty());
        let _ = rt.update(Message::DesktopCommand(DesktopCommand::Quit));
        assert!(!rt.app.is_dirty());
        assert_eq!(store.load_notes().active_note().content, "Q");
    }

    #[test]
    fn single_instance_guard_blocks_second_concurrent_lock_and_releases_on_drop() {
        let id = format!("dev.deenqtt.edgenote.test.{}", Uuid::new_v4());
        #[cfg(target_os = "macos")]
        let lock_path = std::env::temp_dir().join(format!("{id}.lock"));
        #[cfg(target_os = "macos")]
        let key = lock_path.to_string_lossy().into_owned();
        #[cfg(not(target_os = "macos"))]
        let key = id;

        {
            let first = SingleInstance::new(&key).expect("acquire first lock");
            assert!(first.is_single());
            let second = SingleInstance::new(&key).expect("check second lock");
            assert!(!second.is_single());
        }
        let third = SingleInstance::new(&key).expect("re-acquire lock after drop");
        assert!(third.is_single());
        drop(third);

        #[cfg(target_os = "macos")]
        let _ = fs::remove_file(&lock_path);
    }

    #[test]
    fn initial_window_settings_carries_app_icon_and_floating_chrome() {
        let settings = initial_window_settings();
        assert!(!settings.decorations);
        assert!(settings.transparent);
        assert!(!settings.resizable);
        assert_eq!(settings.level, window::Level::AlwaysOnTop);
        assert!(settings.icon.is_some());
    }
}
