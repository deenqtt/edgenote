//! EdgeNote Desktop interaction state machine.
//!
//! Coordinates `edgenote-core` domain state (`NotesState`, `UndoStack`, `AppSettings`,
//! `FileStore`, and layout geometry) with `iced::widget::text_editor::Content` and
//! pure, unit-tested view/drag/save transitions.

use crate::platform::DesktopCommand;
use crate::theme::{detect_system_is_dark, Palette};
use edgenote_core::history::{UndoStack, DEFAULT_MAX_HISTORY};
use edgenote_core::layout::{
    compute_card_rect, compute_expanded_height, compute_min_card_height, compute_pill_rect,
    compute_snap_from_drag, find_monitor_index_at_point, DockEdge, ExpandedHeight, MonitorRect,
    Rect, SnapResult, PILL_HEIGHT, PILL_WINDOW_HEIGHT, PILL_WINDOW_WIDTH, TAB_RAIL_WIDTH,
};
use edgenote_core::notes::{NoteItem, NotesState, MAX_NOTES};
use edgenote_core::settings::{AppSettings, ThemePreference};
use edgenote_core::storage::{FileStore, StorageError};
use iced::widget::text_editor;
use iced::{window, Point, Size};
use std::collections::HashMap;
use std::sync::Arc;

/// Minimum pointer displacement (in logical pixels) before a pill press becomes a drag.
pub const DRAG_THRESHOLD_PX: f32 = 4.0;
/// Typing debounce delay in milliseconds before flushing `notes.json` to disk.
pub const SAVE_DEBOUNCE_MS: u64 = 400;
/// Base minimum card height in logical pixels when few tabs exist.
pub const BASE_MIN_CARD_HEIGHT: i32 = 140;
/// Minimum card height reserved for the inline Settings overlay.
pub const SETTINGS_MIN_CARD_HEIGHT: i32 = 340;
/// Vertical chrome overhead (36 px header + editor vertical padding/borders).
pub const CARD_CHROME_HEIGHT: i32 = 64;
/// Fallback virtual monitor geometry used before OS display enumeration reports bounds.
pub const DEFAULT_MONITOR: MonitorRect = MonitorRect {
    x: 0,
    y: 0,
    width: 1920,
    height: 1080,
};

/// Computes the outer `28 × 76 px` transparent pill window rectangle flush to the docked edge
/// without requiring a full [`EdgeNoteApp`] instance.
pub fn compute_pill_window_rect(
    monitor: MonitorRect,
    top_offset_percent: i32,
    edge: DockEdge,
) -> Rect {
    let pill = compute_pill_rect(monitor, top_offset_percent, false, edge);
    let v_pad = (PILL_WINDOW_HEIGHT - PILL_HEIGHT) / 2;
    let x = match edge {
        DockEdge::Left => monitor.x,
        DockEdge::Right => monitor.x + monitor.width - PILL_WINDOW_WIDTH,
    };
    let y = (pill.y - v_pad).max(monitor.y);
    Rect {
        x,
        y,
        width: PILL_WINDOW_WIDTH,
        height: PILL_WINDOW_HEIGHT,
    }
}

/// Active visual state of the EdgeNote floating window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewMode {
    Collapsed,
    Dragging,
    Expanded,
    Settings,
}

/// Persistence status displayed by the 6 px dot in the card header.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SaveIndicator {
    Saved,
    Saving,
    Error(String),
}

/// Active pointer gesture tracked while pressing/dragging the collapsed edge pill.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DragState {
    pub press_x: f32,
    pub press_y: f32,
    pub current_x: f32,
    pub current_y: f32,
    pub is_dragging: bool,
}

/// Outcome returned by [`EdgeNoteApp::handle_pill_release`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PillReleaseOutcome {
    /// No press was active.
    Ignored,
    /// Pointer moved less than [`DRAG_THRESHOLD_PX`], so the card expanded.
    Expanded,
    /// Pointer dragged at least [`DRAG_THRESHOLD_PX`], so the pill snapped to an edge.
    Snapped(SnapResult),
}

/// Application messages dispatched between EdgeNote Desktop UI views and the `iced` runtime.
#[derive(Debug, Clone)]
pub enum Message {
    // Window & system lifecycle
    WindowOpened {
        id: window::Id,
        position: Option<Point>,
    },
    WindowMoved(Point),
    WindowFocused,
    WindowUnfocused,
    WindowCloseRequested(window::Id),
    MonitorSizeDetected(Option<Size>),
    SystemThemeMode(iced::theme::Mode),
    NativeChromeApplied,
    DesktopCommand(DesktopCommand),

    // Collapsed pill pointer interactions
    PillHoverChanged(bool),
    PillPress,
    CursorMoved(Point),
    MouseLeftReleased,

    // Card header & note actions
    TogglePin,
    CopyAll,
    ClearCopyFeedback(u64),
    ToggleSettings,
    CloseSettings,
    Collapse,
    ToggleExpanded,

    // Protruding side tab rail
    SelectTab(String),
    SelectTabIndex(usize),
    AddTab,
    DeleteTab(String),
    DeleteActiveTab,

    // Editor & independent Undo/Redo history
    EditorAction(text_editor::Action),
    InsertIndent,
    Undo,
    Redo,

    // Persistence debounce
    DebounceFlush(u64),

    // Keyboard shortcuts
    EscapePressed,

    // Inline Settings panel
    SetEdge(DockEdge),
    AdjustCardWidth(i32),
    AdjustTopOffset(i32),
    AdjustMaxHeight(i32),
    AdjustFontSize(i32),
    SetThemePreference(ThemePreference),
    SetAutostart(bool),
}

/// Top-level EdgeNote Desktop state machine.
pub struct EdgeNoteApp {
    store: FileStore,
    notes: NotesState,
    settings: AppSettings,
    histories: HashMap<String, UndoStack>,
    editor_content: text_editor::Content,
    view_mode: ViewMode,
    save_indicator: SaveIndicator,
    dirty_notes: bool,
    save_revision: u64,
    pill_hovered: bool,
    drag: Option<DragState>,
    monitors: Vec<MonitorRect>,
    active_monitor: MonitorRect,
    system_is_dark: bool,
    copy_feedback: bool,
}

impl EdgeNoteApp {
    /// Loads notes and settings from `store` using the default monitor and detected OS theme.
    pub fn new(store: FileStore) -> Self {
        Self::with_monitors(store, vec![DEFAULT_MONITOR], detect_system_is_dark())
    }

    /// Loads notes and settings from `store` with explicit monitor bounds and theme polarity.
    pub fn with_monitors(
        store: FileStore,
        monitors: Vec<MonitorRect>,
        system_is_dark: bool,
    ) -> Self {
        let notes = store.load_notes();
        let settings = store.load_settings();

        let mut histories = HashMap::with_capacity(notes.notes.len());
        for note in &notes.notes {
            histories.insert(
                note.id.clone(),
                UndoStack::new(&note.content, DEFAULT_MAX_HISTORY),
            );
        }

        let editor_content = text_editor::Content::with_text(&notes.active_note().content);
        let active_monitor = monitors.first().copied().unwrap_or(DEFAULT_MONITOR);

        Self {
            store,
            notes,
            settings,
            histories,
            editor_content,
            view_mode: ViewMode::Collapsed,
            save_indicator: SaveIndicator::Saved,
            dirty_notes: false,
            save_revision: 0,
            pill_hovered: false,
            drag: None,
            monitors,
            active_monitor,
            system_is_dark,
            copy_feedback: false,
        }
    }

    /// Returns the backing file store.
    pub fn store(&self) -> &FileStore {
        &self.store
    }

    /// Returns the current multi-note collection state.
    pub fn notes(&self) -> &NotesState {
        &self.notes
    }

    /// Returns the currently active note item.
    pub fn active_note(&self) -> &NoteItem {
        self.notes.active_note()
    }

    /// Returns the current validated application settings.
    pub fn settings(&self) -> &AppSettings {
        &self.settings
    }

    /// Returns the `iced` multiline editor content buffer for the active note.
    pub fn editor_content(&self) -> &text_editor::Content {
        &self.editor_content
    }

    /// Returns the current window view mode.
    pub fn view_mode(&self) -> ViewMode {
        self.view_mode
    }

    /// Returns the current persistence status indicator.
    pub fn save_indicator(&self) -> &SaveIndicator {
        &self.save_indicator
    }

    /// Returns `true` when in-memory note edits have not yet been flushed to disk.
    pub fn is_dirty(&self) -> bool {
        self.dirty_notes
    }

    /// Returns the monotonically increasing revision counter for debounced saves.
    pub fn save_revision(&self) -> u64 {
        self.save_revision
    }

    /// Returns `true` when the collapsed pill is currently hovered.
    pub fn pill_hovered(&self) -> bool {
        self.pill_hovered
    }

    /// Updates pill hover state (ignored outside [`ViewMode::Collapsed`]).
    pub fn set_pill_hovered(&mut self, hovered: bool) {
        self.pill_hovered = hovered && self.view_mode == ViewMode::Collapsed;
    }

    /// Returns active pill drag gesture data, if any.
    pub fn drag_state(&self) -> Option<DragState> {
        self.drag
    }

    /// Returns the active monitor rectangle used for pill/card layout.
    pub fn active_monitor(&self) -> MonitorRect {
        self.active_monitor
    }

    /// Returns all known monitor rectangles.
    pub fn monitors(&self) -> &[MonitorRect] {
        &self.monitors
    }

    /// Replaces known monitors and ensures `active_monitor` stays valid.
    pub fn set_monitors(&mut self, monitors: Vec<MonitorRect>) {
        if !monitors.is_empty() && !monitors.contains(&self.active_monitor) {
            let cx = self.active_monitor.x + self.active_monitor.width / 2;
            let cy = self.active_monitor.y + self.active_monitor.height / 2;
            let idx = find_monitor_index_at_point(&monitors, cx, cy);
            self.active_monitor = monitors[idx];
        }
        self.monitors = monitors;
    }

    /// Explicitly sets the active monitor rectangle.
    pub fn set_active_monitor(&mut self, monitor: MonitorRect) {
        self.active_monitor = monitor;
    }

    /// Returns the last detected OS dark-mode flag.
    pub fn system_is_dark(&self) -> bool {
        self.system_is_dark
    }

    /// Updates the detected OS dark-mode flag (used when `ThemePreference::Auto` is active).
    pub fn set_system_is_dark(&mut self, is_dark: bool) {
        self.system_is_dark = is_dark;
    }

    /// Resolves the active visual [`Palette`] from settings and OS appearance.
    pub fn palette(&self) -> Palette {
        Palette::resolve(self.settings.theme, self.system_is_dark)
    }

    /// Returns the color for the header's 6 px save-status indicator dot.
    pub fn save_dot_color(&self) -> iced::Color {
        let palette = self.palette();
        match self.save_indicator {
            SaveIndicator::Saved => palette.save_dot_saved,
            SaveIndicator::Saving => palette.save_dot_saving,
            SaveIndicator::Error(_) => palette.save_dot_error,
        }
    }

    /// Returns `true` if any note contains non-whitespace characters (controls pill dot).
    pub fn has_any_content(&self) -> bool {
        self.notes.has_any_content()
    }

    /// Returns `true` if another note tab can be added (`notes.len() < MAX_NOTES`).
    pub fn can_add_tab(&self) -> bool {
        self.notes.notes.len() < MAX_NOTES
    }

    /// Returns `true` if tabs can be deleted (`notes.len() > 1`).
    pub fn can_delete_tab(&self) -> bool {
        self.notes.notes.len() > 1
    }

    /// Returns `true` if the active note has an older undo snapshot.
    pub fn can_undo(&self) -> bool {
        self.histories
            .get(&self.notes.active_id)
            .is_some_and(UndoStack::can_undo)
    }

    /// Returns `true` if the active note has a newer redo snapshot.
    pub fn can_redo(&self) -> bool {
        self.histories
            .get(&self.notes.active_id)
            .is_some_and(UndoStack::can_redo)
    }

    /// Returns `true` while transient "Copied" header feedback is active.
    pub fn copy_feedback(&self) -> bool {
        self.copy_feedback
    }

    /// Sets transient "Copied" header feedback state.
    pub fn set_copy_feedback(&mut self, active: bool) {
        self.copy_feedback = active;
    }

    /// Computes the collapsed pill bounds on the active monitor.
    pub fn pill_rect(&self) -> Rect {
        compute_pill_rect(
            self.active_monitor,
            self.settings.top_offset_percent,
            self.pill_hovered,
            self.settings.edge,
        )
    }

    /// Computes the outer `28 × 76 px` transparent pill window rectangle flush to the docked edge.
    pub fn pill_window_rect(&self) -> Rect {
        compute_pill_window_rect(
            self.active_monitor,
            self.settings.top_offset_percent,
            self.settings.edge,
        )
    }

    /// Computes dynamic expanded card height for the active note or settings overlay.
    pub fn expanded_height(&self) -> ExpandedHeight {
        let base_min = compute_min_card_height(self.notes.notes.len(), BASE_MIN_CARD_HEIGHT);
        let min_height = if self.view_mode == ViewMode::Settings {
            base_min.max(SETTINGS_MIN_CARD_HEIGHT)
        } else {
            base_min
        };

        let natural_height = if self.view_mode == ViewMode::Settings {
            (SETTINGS_MIN_CARD_HEIGHT - CARD_CHROME_HEIGHT).max(0) as f32
        } else {
            estimate_text_natural_height(
                &self.notes.active_note().content,
                self.settings.card_width,
                self.settings.font_size,
            )
        };

        compute_expanded_height(
            natural_height,
            CARD_CHROME_HEIGHT,
            self.active_monitor.height,
            min_height,
            self.settings.max_height_percent,
        )
    }

    /// Computes the expanded window bounds (card + protruding side tab rail).
    pub fn card_rect(&self) -> Rect {
        let height = self.expanded_height().height;
        compute_card_rect(
            self.active_monitor,
            self.settings.top_offset_percent,
            self.settings.card_width,
            height,
            self.settings.edge,
            TAB_RAIL_WIDTH,
        )
    }

    /// Computes the target OS window rectangle for the active [`ViewMode`].
    pub fn current_window_rect(&self) -> Rect {
        match self.view_mode {
            ViewMode::Collapsed => self.pill_window_rect(),
            ViewMode::Dragging => match self.drag {
                Some(drag) => Rect {
                    x: drag.current_x.round() as i32 - PILL_WINDOW_WIDTH / 2,
                    y: drag.current_y.round() as i32 - PILL_WINDOW_HEIGHT / 2,
                    width: PILL_WINDOW_WIDTH,
                    height: PILL_WINDOW_HEIGHT,
                },
                None => self.pill_window_rect(),
            },
            ViewMode::Expanded | ViewMode::Settings => self.card_rect(),
        }
    }

    /// Records the start of a pointer press on the collapsed edge pill.
    pub fn handle_pill_press(&mut self, pointer_x: f32, pointer_y: f32) {
        if !matches!(self.view_mode, ViewMode::Collapsed | ViewMode::Dragging) {
            return;
        }
        self.drag = Some(DragState {
            press_x: pointer_x,
            press_y: pointer_y,
            current_x: pointer_x,
            current_y: pointer_y,
            is_dragging: false,
        });
    }

    /// Updates pointer coordinates during a pill press; enters [`ViewMode::Dragging`] once
    /// pointer movement reaches [`DRAG_THRESHOLD_PX`]. Returns `true` while dragging.
    pub fn handle_pill_move(&mut self, pointer_x: f32, pointer_y: f32) -> bool {
        let Some(drag) = &mut self.drag else {
            return false;
        };
        drag.current_x = pointer_x;
        drag.current_y = pointer_y;

        if !drag.is_dragging {
            let distance = (pointer_x - drag.press_x).hypot(pointer_y - drag.press_y);
            if distance >= DRAG_THRESHOLD_PX {
                drag.is_dragging = true;
                self.view_mode = ViewMode::Dragging;
            }
        }
        drag.is_dragging
    }

    /// Finishes a pill press/drag gesture: clicks (`< 4 px`) expand the card; drags (`>= 4 px`)
    /// snap to the containing/nearest monitor's left or right edge and persist settings.
    pub fn handle_pill_release(&mut self, pointer_x: f32, pointer_y: f32) -> PillReleaseOutcome {
        let Some(drag) = self.drag.take() else {
            return PillReleaseOutcome::Ignored;
        };

        let distance = (pointer_x - drag.press_x).hypot(pointer_y - drag.press_y);
        let was_dragging = drag.is_dragging
            || distance >= DRAG_THRESHOLD_PX
            || self.view_mode == ViewMode::Dragging;

        if !was_dragging {
            self.expand();
            return PillReleaseOutcome::Expanded;
        }

        let px = pointer_x.round() as i32;
        let py = pointer_y.round() as i32;
        if !self.monitors.is_empty() {
            let idx = find_monitor_index_at_point(&self.monitors, px, py);
            self.active_monitor = self.monitors[idx];
        }

        let snap = compute_snap_from_drag(self.active_monitor, px, py);
        self.settings.edge = snap.edge;
        self.settings.top_offset_percent = snap.top_offset_percent;
        self.settings = self.settings.clone().clamped();
        let _ = self.save_settings();

        self.view_mode = ViewMode::Collapsed;
        self.pill_hovered = false;

        PillReleaseOutcome::Snapped(snap)
    }

    /// Expands the floating card for editing.
    pub fn expand(&mut self) {
        self.view_mode = ViewMode::Expanded;
        self.pill_hovered = false;
        self.drag = None;
    }

    /// Synchronously flushes any dirty notes and collapses back to the edge pill.
    pub fn collapse(&mut self) {
        if self.dirty_notes {
            let _ = self.flush_now();
        }
        self.view_mode = ViewMode::Collapsed;
        self.pill_hovered = false;
        self.drag = None;
        self.copy_feedback = false;
    }

    /// Toggles between collapsed pill and expanded floating card.
    pub fn toggle_expanded(&mut self) {
        match self.view_mode {
            ViewMode::Collapsed | ViewMode::Dragging => self.expand(),
            ViewMode::Expanded | ViewMode::Settings => self.collapse(),
        }
    }

    /// Opens the inline Settings overlay inside the floating card.
    pub fn open_settings(&mut self) {
        self.view_mode = ViewMode::Settings;
        self.pill_hovered = false;
        self.drag = None;
    }

    /// Closes the inline Settings overlay and returns to the active note editor.
    pub fn close_settings(&mut self) {
        if self.view_mode == ViewMode::Settings {
            self.view_mode = ViewMode::Expanded;
        }
    }

    /// Toggles the inline Settings overlay.
    pub fn toggle_settings(&mut self) {
        if self.view_mode == ViewMode::Settings {
            self.close_settings();
        } else {
            self.open_settings();
        }
    }

    /// Handles the `Esc` shortcut: closes Settings if open, else collapses when unpinned.
    pub fn on_escape(&mut self) {
        match self.view_mode {
            ViewMode::Settings => self.close_settings(),
            ViewMode::Expanded if !self.settings.pinned => self.collapse(),
            _ => {}
        }
    }

    /// Handles window focus loss: cancels any active pill drag back to `Collapsed`, collapses an
    /// expanded card when unpinned, and keeps an expanded card visible when pinned.
    /// Returns `true` if the view mode transitioned back to `Collapsed`.
    pub fn on_unfocused(&mut self) -> bool {
        if self.view_mode == ViewMode::Dragging || self.drag.is_some() {
            self.drag = None;
            self.pill_hovered = false;
            if self.view_mode == ViewMode::Dragging {
                self.view_mode = ViewMode::Collapsed;
                return true;
            }
            return false;
        }
        if self.settings.pinned {
            return false;
        }
        if matches!(self.view_mode, ViewMode::Expanded | ViewMode::Settings) {
            self.collapse();
            return true;
        }
        false
    }

    /// Appends a new empty note tab (up to `MAX_NOTES = 12`), activates it, and seeds its `UndoStack`.
    pub fn add_tab(&mut self) -> Option<String> {
        let new_id = self.notes.add_note()?.id.clone();
        self.histories
            .insert(new_id.clone(), UndoStack::new("", DEFAULT_MAX_HISTORY));
        self.editor_content = text_editor::Content::with_text("");
        if self.view_mode == ViewMode::Settings {
            self.view_mode = ViewMode::Expanded;
        }
        self.mark_dirty();
        Some(new_id)
    }

    /// Activates the tab matching `id`, preserving independent per-note undo history.
    /// Clicking the already-active tab while in [`ViewMode::Settings`] returns to
    /// [`ViewMode::Expanded`] without marking notes dirty.
    pub fn select_tab(&mut self, id: &str) -> bool {
        if id == self.notes.active_id {
            if self.view_mode == ViewMode::Settings {
                self.view_mode = ViewMode::Expanded;
                return true;
            }
            return false;
        }
        if !self.notes.set_active(id) {
            return false;
        }
        let content = self.notes.active_note().content.clone();
        self.histories
            .entry(self.notes.active_id.clone())
            .or_insert_with(|| UndoStack::new(&content, DEFAULT_MAX_HISTORY));
        self.editor_content = text_editor::Content::with_text(&content);
        if self.view_mode == ViewMode::Settings {
            self.view_mode = ViewMode::Expanded;
        }
        self.mark_dirty();
        true
    }

    /// Activates the tab at zero-based `index` (for `Ctrl/Cmd+1..9`).
    pub fn select_tab_by_index(&mut self, index: usize) -> bool {
        let Some(id) = self.notes.notes.get(index).map(|n| n.id.clone()) else {
            return false;
        };
        self.select_tab(&id)
    }

    /// Deletes the tab matching `id` (never deleting the last remaining note), cleans up its
    /// `UndoStack`, reloads the fallback note, and flushes `notes.json` synchronously.
    pub fn delete_tab(&mut self, id: &str) -> bool {
        if !self.notes.delete_note(id) {
            return false;
        }
        self.histories.remove(id);
        let content = self.notes.active_note().content.clone();
        self.histories
            .entry(self.notes.active_id.clone())
            .or_insert_with(|| UndoStack::new(&content, DEFAULT_MAX_HISTORY));
        self.editor_content = text_editor::Content::with_text(&content);
        self.mark_dirty();
        let _ = self.flush_now();
        true
    }

    /// Deletes the currently active tab (`Ctrl/Cmd+W`).
    pub fn delete_active_tab(&mut self) -> bool {
        let active_id = self.notes.active_id.clone();
        self.delete_tab(&active_id)
    }

    /// Applies an `iced` [`text_editor::Action`] to the active buffer and records history if text changed.
    /// Non-edit actions (`Move`, `Click`, `Drag`, `Select`, `Scroll`) return `false` immediately
    /// without cloning buffer contents.
    pub fn apply_editor_action(&mut self, action: text_editor::Action) -> bool {
        let is_edit = action.is_edit();
        self.editor_content.perform(action);
        if !is_edit {
            return false;
        }
        let new_text = self.editor_content.text();
        self.apply_active_text(new_text)
    }

    /// Inserts two spaces at the editor caret (matching GNOME EdgeNote `Tab` indent behavior).
    pub fn insert_indent(&mut self) -> bool {
        self.apply_editor_action(text_editor::Action::Edit(text_editor::Edit::Paste(
            Arc::new("  ".to_string()),
        )))
    }

    /// Replaces the active note's content, pushes a snapshot to its `UndoStack`, and marks dirty.
    pub fn set_active_content(&mut self, content: impl Into<String>) -> bool {
        let value = content.into();
        if self.notes.active_note().content == value {
            return false;
        }
        self.editor_content = text_editor::Content::with_text(&value);
        self.apply_active_text(value)
    }

    /// Steps backward one snapshot in the active note's independent [`UndoStack`].
    pub fn undo(&mut self) -> bool {
        let active_id = self.notes.active_id.clone();
        let Some(prev) = self
            .histories
            .get_mut(&active_id)
            .and_then(|stack| stack.undo().map(str::to_owned))
        else {
            return false;
        };

        self.notes.update_content(&active_id, prev.clone());
        self.editor_content = text_editor::Content::with_text(&prev);
        self.mark_dirty();
        true
    }

    /// Steps forward one snapshot in the active note's independent [`UndoStack`].
    pub fn redo(&mut self) -> bool {
        let active_id = self.notes.active_id.clone();
        let Some(next) = self
            .histories
            .get_mut(&active_id)
            .and_then(|stack| stack.redo().map(str::to_owned))
        else {
            return false;
        };

        self.notes.update_content(&active_id, next.clone());
        self.editor_content = text_editor::Content::with_text(&next);
        self.mark_dirty();
        true
    }

    /// Marks the note collection dirty, switches indicator to [`SaveIndicator::Saving`], and
    /// returns the new debounce revision token.
    pub fn mark_dirty(&mut self) -> u64 {
        self.dirty_notes = true;
        self.save_indicator = SaveIndicator::Saving;
        self.save_revision = self.save_revision.wrapping_add(1);
        self.save_revision
    }

    /// Atomically persists `notes.json` immediately and transitions `SaveIndicator` to `Saved`
    /// (or `Error` while keeping in-memory edits intact on I/O failure).
    pub fn flush_now(&mut self) -> Result<(), StorageError> {
        match self.store.save_notes(&self.notes) {
            Ok(()) => {
                self.dirty_notes = false;
                self.save_indicator = SaveIndicator::Saved;
                Ok(())
            }
            Err(err) => {
                self.dirty_notes = true;
                self.save_indicator = SaveIndicator::Error(err.to_string());
                Err(err)
            }
        }
    }

    /// Flushes `notes.json` only if `revision` matches the latest pending dirty revision.
    /// Returns `Ok(true)` if a write occurred, `Ok(false)` if stale or already clean.
    pub fn flush_if_revision(&mut self, revision: u64) -> Result<bool, StorageError> {
        if self.dirty_notes && self.save_revision == revision {
            self.flush_now()?;
            return Ok(true);
        }
        Ok(false)
    }

    /// Toggles pin-on-top mode and persists `settings.json`. Returns the new `pinned` state.
    pub fn toggle_pin(&mut self) -> bool {
        self.settings.pinned = !self.settings.pinned;
        let _ = self.save_settings();
        self.settings.pinned
    }

    /// Updates docked screen edge and persists settings.
    pub fn set_edge(&mut self, edge: DockEdge) {
        let _ = self.update_settings(|s| s.edge = edge);
    }

    /// Updates card width (clamped to `240..=560`) and persists settings.
    pub fn set_card_width(&mut self, width: i32) {
        let _ = self.update_settings(|s| s.card_width = width);
    }

    /// Updates vertical top offset percentage (clamped to `4..=86`) and persists settings.
    pub fn set_top_offset_percent(&mut self, percent: i32) {
        let _ = self.update_settings(|s| s.top_offset_percent = percent);
    }

    /// Updates maximum auto-height percentage (clamped to `25..=85`) and persists settings.
    pub fn set_max_height_percent(&mut self, percent: i32) {
        let _ = self.update_settings(|s| s.max_height_percent = percent);
    }

    /// Updates editor font size (clamped to `10..=22`) and persists settings.
    pub fn set_font_size(&mut self, size: i32) {
        let _ = self.update_settings(|s| s.font_size = size);
    }

    /// Updates theme preference (`Auto` / `Dark` / `Light`) and persists settings.
    pub fn set_theme_preference(&mut self, theme: ThemePreference) {
        let _ = self.update_settings(|s| s.theme = theme);
    }

    /// Updates launch-at-login preference and persists settings.
    pub fn set_autostart(&mut self, enabled: bool) {
        let _ = self.update_settings(|s| s.autostart = enabled);
    }

    /// Updates global toggle shortcut string and persists settings.
    pub fn set_global_shortcut(&mut self, shortcut: impl Into<String>) {
        let value = shortcut.into();
        let _ = self.update_settings(|s| s.global_shortcut = value);
    }

    /// Mutates settings, enforces all numeric bounds via [`AppSettings::clamped`], and persists.
    pub fn update_settings(
        &mut self,
        mutate: impl FnOnce(&mut AppSettings),
    ) -> Result<(), StorageError> {
        mutate(&mut self.settings);
        self.settings = self.settings.clone().clamped();
        self.save_settings()
    }

    /// Persists clamped `settings.json` atomically, updating `SaveIndicator` on failure and
    /// clearing a prior error indicator on recovery when notes are clean.
    pub fn save_settings(&mut self) -> Result<(), StorageError> {
        self.settings = self.settings.clone().clamped();
        if let Err(err) = self.store.save_settings(&self.settings) {
            self.save_indicator = SaveIndicator::Error(err.to_string());
            return Err(err);
        }
        if !self.dirty_notes && matches!(self.save_indicator, SaveIndicator::Error(_)) {
            self.save_indicator = SaveIndicator::Saved;
        }
        Ok(())
    }

    fn apply_active_text(&mut self, new_text: String) -> bool {
        let active_id = self.notes.active_id.clone();
        if !self.notes.update_content(&active_id, new_text.clone()) {
            return false;
        }
        self.histories
            .entry(active_id)
            .or_insert_with(|| UndoStack::new("", DEFAULT_MAX_HISTORY))
            .push(new_text);
        self.mark_dirty();
        true
    }
}

fn estimate_text_natural_height(text: &str, card_width: i32, font_size: i32) -> f32 {
    let font = font_size.max(10) as f32;
    let line_height = font * 1.45;
    let available_width = (card_width - 36).max(120) as f32;
    let avg_char_width = (font * 0.58).max(1.0);
    let chars_per_line = (available_width / avg_char_width).floor().max(1.0) as usize;

    let visual_lines: usize = text
        .split('\n')
        .map(|line| {
            let len = line.chars().count();
            if len == 0 {
                1
            } else {
                len.div_ceil(chars_per_line)
            }
        })
        .sum();

    (visual_lines.max(1) as f32) * line_height
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::{Path, PathBuf};
    use uuid::Uuid;

    struct TestDir(PathBuf);

    impl TestDir {
        fn new() -> Self {
            let path = std::env::temp_dir().join(format!("edgenote-app-test-{}", Uuid::new_v4()));
            fs::create_dir_all(&path).expect("create test temp dir");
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

    fn test_app(dir: &TestDir) -> EdgeNoteApp {
        let store = FileStore::new(dir.path()).expect("create FileStore");
        EdgeNoteApp::with_monitors(store, vec![DEFAULT_MONITOR], true)
    }

    #[test]
    fn pill_click_under_4px_expands_card() {
        let dir = TestDir::new();
        let mut app = test_app(&dir);
        assert_eq!(app.view_mode(), ViewMode::Collapsed);

        app.handle_pill_press(1910.0, 120.0);
        // Move 3.0 px (< DRAG_THRESHOLD_PX = 4.0)
        assert!(!app.handle_pill_move(1907.0, 120.0));
        assert_eq!(app.view_mode(), ViewMode::Collapsed);

        let outcome = app.handle_pill_release(1907.0, 120.0);
        assert_eq!(outcome, PillReleaseOutcome::Expanded);
        assert_eq!(app.view_mode(), ViewMode::Expanded);
        assert!(app.drag_state().is_none());
    }

    #[test]
    fn pill_drag_at_or_above_4px_enters_dragging_and_snaps_across_monitors() {
        let dir = TestDir::new();
        let store = FileStore::new(dir.path()).expect("create FileStore");
        let monitors = vec![
            MonitorRect {
                x: 0,
                y: 0,
                width: 1920,
                height: 1080,
            },
            MonitorRect {
                x: 1920,
                y: 0,
                width: 1920,
                height: 1080,
            },
        ];
        let mut app = EdgeNoteApp::with_monitors(store.clone(), monitors.clone(), true);

        app.handle_pill_press(1910.0, 120.0);
        // Exactly 4.0 px displacement triggers Dragging
        assert!(app.handle_pill_move(1906.0, 120.0));
        assert_eq!(app.view_mode(), ViewMode::Dragging);

        // Release on left half of second monitor around y = 540
        let outcome = app.handle_pill_release(2100.0, 540.0);
        assert_eq!(
            outcome,
            PillReleaseOutcome::Snapped(SnapResult {
                edge: DockEdge::Left,
                top_offset_percent: 47,
            })
        );
        assert_eq!(app.view_mode(), ViewMode::Collapsed);
        assert_eq!(app.active_monitor(), monitors[1]);
        assert_eq!(app.settings().edge, DockEdge::Left);
        assert_eq!(app.settings().top_offset_percent, 47);

        // Persisted to settings.json
        let persisted = store.load_settings();
        assert_eq!(persisted.edge, DockEdge::Left);
        assert_eq!(persisted.top_offset_percent, 47);
    }

    #[test]
    fn release_without_press_is_ignored() {
        let dir = TestDir::new();
        let mut app = test_app(&dir);
        assert_eq!(
            app.handle_pill_release(100.0, 100.0),
            PillReleaseOutcome::Ignored
        );
        assert_eq!(app.view_mode(), ViewMode::Collapsed);
    }

    #[test]
    fn on_unfocused_collapses_and_flushes_when_unpinned_but_stays_expanded_when_pinned() {
        let dir = TestDir::new();
        let mut app = test_app(&dir);
        app.expand();
        app.set_active_content("draft note");
        assert_eq!(app.save_indicator(), &SaveIndicator::Saving);

        // Unpinned: collapses and flushes synchronously
        assert!(!app.settings().pinned);
        assert!(app.on_unfocused());
        assert_eq!(app.view_mode(), ViewMode::Collapsed);
        assert_eq!(app.save_indicator(), &SaveIndicator::Saved);
        assert!(!app.is_dirty());
        assert_eq!(app.store().load_notes().active_note().content, "draft note");

        // Pinned: stays Expanded on focus loss
        app.expand();
        assert!(app.toggle_pin());
        assert!(!app.on_unfocused());
        assert_eq!(app.view_mode(), ViewMode::Expanded);

        // Escape closes Settings -> Expanded, and does not collapse when pinned
        app.open_settings();
        assert_eq!(app.view_mode(), ViewMode::Settings);
        app.on_escape();
        assert_eq!(app.view_mode(), ViewMode::Expanded);
        app.on_escape();
        assert_eq!(app.view_mode(), ViewMode::Expanded);

        // Unpin then Escape collapses
        assert!(!app.toggle_pin());
        app.on_escape();
        assert_eq!(app.view_mode(), ViewMode::Collapsed);
    }

    #[test]
    fn tabs_add_select_delete_enforce_bounds_and_preserve_per_note_undo_stacks() {
        let dir = TestDir::new();
        let mut app = test_app(&dir);

        // Edit note-1
        assert!(app.set_active_content("n1-v1"));
        assert!(app.set_active_content("n1-v2"));
        assert_eq!(app.editor_content().text(), "n1-v2");

        // Add note-2 and edit independently
        let id2 = app.add_tab().expect("add 2nd tab");
        assert_eq!(id2, "note-2");
        assert_eq!(app.editor_content().text(), "");
        assert!(app.set_active_content("n2-v1"));
        assert!(app.set_active_content("n2-v2"));

        // Undo in note-2 only affects note-2
        assert!(app.undo());
        assert_eq!(app.active_note().content, "n2-v1");
        assert_eq!(app.editor_content().text(), "n2-v1");

        // Switch back to note-1: its independent UndoStack is intact at "n1-v2"
        assert!(app.select_tab("note-1"));
        assert_eq!(app.active_note().content, "n1-v2");
        assert_eq!(app.editor_content().text(), "n1-v2");
        assert!(app.undo());
        assert_eq!(app.active_note().content, "n1-v1");
        assert!(app.redo());
        assert_eq!(app.active_note().content, "n1-v2");

        // Switch back to note-2 via index: its redo branch ("n2-v2") is still preserved!
        assert!(app.select_tab_by_index(1));
        assert_eq!(app.active_note().id, "note-2");
        assert!(app.can_redo());
        assert!(app.redo());
        assert_eq!(app.active_note().content, "n2-v2");

        // Fill up to MAX_NOTES (12); 13th returns None
        for _ in 2..MAX_NOTES {
            assert!(app.add_tab().is_some());
        }
        assert_eq!(app.notes().notes.len(), MAX_NOTES);
        assert!(!app.can_add_tab());
        assert!(app.add_tab().is_none());

        // Delete tabs down to 1; delete_tab flushes synchronously and never leaves 0 tabs
        while app.notes().notes.len() > 1 {
            assert!(app.delete_active_tab());
            assert_eq!(app.save_indicator(), &SaveIndicator::Saved);
            assert!(!app.is_dirty());
        }
        assert_eq!(app.notes().notes.len(), 1);
        assert!(!app.can_delete_tab());
        assert!(!app.delete_active_tab());
        assert_eq!(app.notes().notes.len(), 1);
    }

    #[test]
    fn editor_actions_undo_redo_and_debounced_or_immediate_flush_work() {
        let dir = TestDir::new();
        let mut app = test_app(&dir);
        app.expand();

        // Typing via iced text_editor::Action + Tab indent
        assert!(app.apply_editor_action(text_editor::Action::Edit(text_editor::Edit::Insert('H'),)));
        assert!(app.apply_editor_action(text_editor::Action::Edit(text_editor::Edit::Insert('i'),)));
        assert!(app.insert_indent());
        assert_eq!(app.active_note().content, "Hi  ");
        assert_eq!(app.editor_content().text(), "Hi  ");
        assert!(app.has_any_content());
        assert_eq!(app.save_indicator(), &SaveIndicator::Saving);

        let stale_rev = app.save_revision();

        // Undo marks Saving and advances revision
        assert!(app.undo());
        assert_eq!(app.active_note().content, "Hi");
        assert_eq!(app.save_indicator(), &SaveIndicator::Saving);
        assert_ne!(app.save_revision(), stale_rev);

        // Stale debounce timer does NOT flush
        assert!(!app.flush_if_revision(stale_rev).expect("stale check"));
        assert!(app.is_dirty());

        // Redo marks Saving and advances revision again
        assert!(app.redo());
        assert_eq!(app.active_note().content, "Hi  ");
        assert_eq!(app.save_indicator(), &SaveIndicator::Saving);

        // Matching revision flushes atomically and clears Saving -> Saved
        let current_rev = app.save_revision();
        assert!(app.flush_if_revision(current_rev).expect("flush current"));
        assert_eq!(app.save_indicator(), &SaveIndicator::Saved);
        assert!(!app.is_dirty());

        // Reload from disk confirms atomic write
        let reloaded = app.store().load_notes();
        assert_eq!(reloaded.active_note().content, "Hi  ");

        // Explicit flush_now on clean state also succeeds cleanly
        app.flush_now().expect("flush_now");
        assert_eq!(app.save_indicator(), &SaveIndicator::Saved);
    }

    #[test]
    fn flush_failure_preserves_in_memory_edits_and_sets_error_indicator() {
        let dir = TestDir::new();
        let mut app = test_app(&dir);
        app.set_active_content("do not lose this");

        // Block notes.json with a directory so atomic rename fails
        fs::create_dir_all(app.store().notes_path()).expect("create blocking dir");

        let res = app.flush_now();
        assert!(res.is_err());
        assert!(app.is_dirty());
        assert!(matches!(app.save_indicator(), SaveIndicator::Error(_)));
        assert_eq!(app.active_note().content, "do not lose this");

        // Remove blocker and retry flush -> recovers to Saved
        fs::remove_dir(app.store().notes_path()).expect("remove blocking dir");
        app.flush_now().expect("retry flush succeeds");
        assert_eq!(app.save_indicator(), &SaveIndicator::Saved);
        assert_eq!(
            app.store().load_notes().active_note().content,
            "do not lose this"
        );
    }

    #[test]
    fn settings_setters_clamp_bounds_and_persist_cleanly() {
        let dir = TestDir::new();
        let mut app = test_app(&dir);

        app.set_edge(DockEdge::Left);
        app.set_card_width(999); // clamps to 560
        app.set_top_offset_percent(-20); // clamps to 4
        app.set_max_height_percent(99); // clamps to 85
        app.set_font_size(2); // clamps to 10
        app.set_theme_preference(ThemePreference::Light);
        app.set_autostart(true);
        app.set_global_shortcut("Ctrl+Shift+E");

        let s = app.settings();
        assert_eq!(s.edge, DockEdge::Left);
        assert_eq!(s.card_width, 560);
        assert_eq!(s.top_offset_percent, 4);
        assert_eq!(s.max_height_percent, 85);
        assert_eq!(s.font_size, 10);
        assert_eq!(s.theme, ThemePreference::Light);
        assert!(s.autostart);
        assert_eq!(s.global_shortcut, "Ctrl+Shift+E");
        assert_eq!(app.palette(), Palette::light());

        // Reload from FileStore verifies every clamped value persisted
        let persisted = app.store().load_settings();
        assert_eq!(&persisted, s);

        // Switching to Auto follows system_is_dark dynamically
        app.set_theme_preference(ThemePreference::Auto);
        app.set_system_is_dark(true);
        assert_eq!(app.palette(), Palette::dark());
        app.set_system_is_dark(false);
        assert_eq!(app.palette(), Palette::light());
    }

    #[test]
    fn geometry_helpers_reflect_edge_content_growth_and_settings_overlay() {
        let dir = TestDir::new();
        let mut app = test_app(&dir);

        let pill = app.pill_rect();
        assert_eq!(pill.x, 1920 - 14);
        assert_eq!(pill.width, 14);

        app.set_pill_hovered(true);
        assert_eq!(app.pill_rect().width, 22);

        app.expand();
        let short_height = app.expanded_height();
        assert_eq!(short_height.height, BASE_MIN_CARD_HEIGHT);
        assert!(!short_height.scrollable);

        // Long text grows up to maxHeightPercent (60% of 1080 = 648) and becomes scrollable
        let many_lines = (0..60)
            .map(|i| format!("Line {i}: some scratchpad text"))
            .collect::<Vec<_>>()
            .join("\n");
        app.set_active_content(many_lines);
        let tall = app.expanded_height();
        assert_eq!(tall.height, 648);
        assert!(tall.scrollable);

        let card = app.card_rect();
        assert_eq!(card.width, 320 + TAB_RAIL_WIDTH);
        assert_eq!(card.height, 648);

        // Settings overlay enforces minimum settings height even on empty note
        app.set_active_content("");
        app.open_settings();
        assert!(app.expanded_height().height >= SETTINGS_MIN_CARD_HEIGHT);
    }

    #[test]
    fn toggle_helpers_save_dot_color_and_settings_tab_return_work() {
        let dir = TestDir::new();
        let mut app = test_app(&dir);

        // Save dot reflects Saved / Saving / Error in dark mode
        assert_eq!(app.save_dot_color(), Palette::dark().save_dot_saved);
        app.set_active_content("unsaved");
        assert_eq!(app.save_dot_color(), Palette::dark().save_dot_saving);

        // toggle_expanded expands from Collapsed and collapses (flushing) from Expanded
        app.toggle_expanded();
        assert_eq!(app.view_mode(), ViewMode::Expanded);
        app.toggle_expanded();
        assert_eq!(app.view_mode(), ViewMode::Collapsed);
        assert_eq!(app.save_indicator(), &SaveIndicator::Saved);

        // toggle_settings toggles Settings <-> Expanded; adding a tab exits Settings to Expanded
        app.expand();
        app.toggle_settings();
        assert_eq!(app.view_mode(), ViewMode::Settings);
        assert!(app.add_tab().is_some());
        assert_eq!(app.view_mode(), ViewMode::Expanded);

        // Selecting an existing tab while in Settings also returns to Expanded
        app.open_settings();
        assert!(app.select_tab("note-1"));
        assert_eq!(app.view_mode(), ViewMode::Expanded);

        // Pill press is ignored while already expanded
        app.handle_pill_press(10.0, 10.0);
        assert!(app.drag_state().is_none());
    }

    #[test]
    fn non_edit_editor_actions_return_false_without_marking_dirty() {
        let dir = TestDir::new();
        let mut app = test_app(&dir);
        app.expand();
        app.set_active_content("hello\nworld");
        app.flush_now().expect("flush initial note");

        let rev_before = app.save_revision();
        assert!(!app.is_dirty());
        assert_eq!(app.save_indicator(), &SaveIndicator::Saved);

        assert!(!app.apply_editor_action(text_editor::Action::Move(text_editor::Motion::Left)));
        assert!(!app.apply_editor_action(text_editor::Action::Scroll { lines: 1 }));
        assert!(!app.apply_editor_action(text_editor::Action::SelectAll));

        assert!(!app.is_dirty());
        assert_eq!(app.save_revision(), rev_before);
        assert_eq!(app.save_indicator(), &SaveIndicator::Saved);
    }

    #[test]
    fn selecting_already_active_tab_exits_settings_without_marking_dirty() {
        let dir = TestDir::new();
        let mut app = test_app(&dir);
        app.expand();
        app.open_settings();
        assert_eq!(app.view_mode(), ViewMode::Settings);

        let rev_before = app.save_revision();
        assert!(!app.is_dirty());

        // Clicking the already-active tab returns from Settings -> Expanded without dirtying notes
        assert!(app.select_tab("note-1"));
        assert_eq!(app.view_mode(), ViewMode::Expanded);
        assert!(!app.is_dirty());
        assert_eq!(app.save_revision(), rev_before);
        assert_eq!(app.save_indicator(), &SaveIndicator::Saved);

        // Selecting already-active tab while already Expanded remains a no-op returning false
        assert!(!app.select_tab("note-1"));
    }

    #[test]
    fn save_settings_recovery_clears_error_indicator_when_notes_are_clean() {
        let dir = TestDir::new();
        let mut app = test_app(&dir);

        // Block settings.json with a directory to force an error
        fs::create_dir_all(app.store().settings_path()).expect("create blocking dir");
        assert!(app.save_settings().is_err());
        assert!(matches!(app.save_indicator(), SaveIndicator::Error(_)));

        // Remove blocker and retry save_settings -> restores SaveIndicator::Saved
        fs::remove_dir(app.store().settings_path()).expect("remove blocking dir");
        app.save_settings().expect("retry save_settings");
        assert_eq!(app.save_indicator(), &SaveIndicator::Saved);
    }

    #[test]
    fn current_window_rect_tracks_collapsed_dragging_expanded_and_settings() {
        let dir = TestDir::new();
        let mut app = test_app(&dir);

        // Collapsed Right: 28x76 flush against right monitor edge, invariant under hover
        let right_collapsed = app.current_window_rect();
        assert_eq!(
            right_collapsed,
            Rect {
                x: 1920 - PILL_WINDOW_WIDTH,
                y: 108 - 6,
                width: PILL_WINDOW_WIDTH,
                height: PILL_WINDOW_HEIGHT,
            }
        );
        app.set_pill_hovered(true);
        assert_eq!(app.current_window_rect(), right_collapsed);

        // Collapsed Left: flush against left monitor edge
        app.set_edge(DockEdge::Left);
        let left_collapsed = app.current_window_rect();
        assert_eq!(left_collapsed.x, 0);
        assert_eq!(left_collapsed.width, PILL_WINDOW_WIDTH);
        assert_eq!(left_collapsed.height, PILL_WINDOW_HEIGHT);

        // Dragging: 28x76 centered on active pointer coordinates
        app.handle_pill_press(10.0, 140.0);
        assert!(app.handle_pill_move(500.0, 300.0));
        assert_eq!(
            app.current_window_rect(),
            Rect {
                x: 500 - PILL_WINDOW_WIDTH / 2,
                y: 300 - PILL_WINDOW_HEIGHT / 2,
                width: PILL_WINDOW_WIDTH,
                height: PILL_WINDOW_HEIGHT,
            }
        );

        // Expanded & Settings return card_rect()
        app.expand();
        assert_eq!(app.current_window_rect(), app.card_rect());
        assert_eq!(app.current_window_rect().width, 320 + TAB_RAIL_WIDTH);

        app.open_settings();
        assert_eq!(app.current_window_rect(), app.card_rect());
        assert!(app.current_window_rect().height >= SETTINGS_MIN_CARD_HEIGHT);
    }

    #[test]
    fn on_unfocused_cancels_mid_drag_cleanly_even_when_pinned() {
        let dir = TestDir::new();
        let mut app = test_app(&dir);
        app.toggle_pin();
        assert!(app.settings().pinned);

        // Start dragging the collapsed pill
        app.handle_pill_press(1910.0, 140.0);
        assert!(app.handle_pill_move(1700.0, 260.0));
        assert_eq!(app.view_mode(), ViewMode::Dragging);
        assert!(app.drag_state().is_some());

        // Focus loss mid-drag cancels drag cleanly and returns to Collapsed
        assert!(app.on_unfocused());
        assert_eq!(app.view_mode(), ViewMode::Collapsed);
        assert!(app.drag_state().is_none());
        assert!(!app.pill_hovered());
    }
}
