import Clutter from 'gi://Clutter';
import GLib from 'gi://GLib';
import Meta from 'gi://Meta';
import Pango from 'gi://Pango';
import Shell from 'gi://Shell';
import St from 'gi://St';
import * as Main from 'resource:///org/gnome/shell/ui/main.js';

import { UndoStack } from '../lib/history.js';
import {
    PILL_HEIGHT,
    PILL_WIDTH_DRAG,
    TAB_RAIL_WIDTH,
    clamp,
    computeCardRect,
    computeExpandedHeight,
    computeMinCardHeight,
    computePillRect,
    computeSnapFromDrag,
    findMonitorIndexAtPoint,
    normalizeEdge,
} from '../lib/layout.js';
import {
    MAX_NOTES,
    addNote,
    deleteNote,
    getActiveNote,
    hasAnyContent,
    setActiveNote,
    updateNoteContent,
} from '../lib/notes.js';

const HEADER_HEIGHT = 36;
const EDITOR_VERTICAL_PADDING = 28;
const BASE_MIN_CARD_HEIGHT = 140;
const EDGE_MARGIN = 10;
const DRAG_THRESHOLD_PX = 6;

const THEME_TEXT_COLORS = {
    dark: {
        text: '#f3f4f6',
        cursor: '#e95420',
        selectionBg: '#e9542061',
        selectionText: '#ffffff',
    },
    light: {
        text: '#18181b',
        cursor: '#e95420',
        selectionBg: '#e954203d',
        selectionText: '#18181b',
    },
};

function parseColor(colorStr) {
    try {
        if (typeof Clutter.Color?.from_string === 'function') {
            const [ok, color] = Clutter.Color.from_string(colorStr);
            if (ok)
                return color;
        }
    } catch (_err) {
        // Fallback ignored on older/newer Clutter builds
    }
    return null;
}

function pointInActor(actor, x, y) {
    if (!actor || !actor.visible)
        return false;
    const [ax, ay] = actor.get_transformed_position();
    const [aw, ah] = actor.get_transformed_size();
    return x >= ax && x <= ax + aw && y >= ay && y <= ay + ah;
}

export class EdgeNoteOverlay {
    constructor({ settings, storage, isDark }) {
        this._settings = settings;
        this._storage = storage;
        this._isDark = Boolean(isDark);

        this._isExpanded = false;
        this._isCollapsing = false;
        this._isPinned = false;
        this._isHovered = false;
        this._isDragging = false;
        this._dragGrab = null;
        this._dragCaptureId = 0;
        this._dragState = null;
        this._savingDragSettings = false;

        this._grab = null;
        this._capturedEventId = 0;
        this._suppressHistory = false;
        this._suppressTextSignals = false;
        this._heightIdleId = 0;
        this._cursorIdleId = 0;
        this._copyTimerId = 0;
        this._chromeMounted = false;

        this._state = this._storage.loadState();
        this._histories = new Map();
        this._scrollPositions = new Map();
        for (const note of this._state.notes)
            this._histories.set(note.id, new UndoStack(note.content, 100));

        this._buildUI();
        this._mountChrome();
        this._syncEdgeClasses();
        this._rebuildTabRail();
        this._loadActiveNoteIntoEditor();
        this._applyTheme();
        this._applyFontSize();
        this._repositionImmediate();
    }

    _getEdge() {
        return normalizeEdge(this._settings.get_string('dock-edge'));
    }

    _getActiveHistory() {
        const active = getActiveNote(this._state);
        if (!this._histories.has(active.id))
            this._histories.set(active.id, new UndoStack(active.content, 100));
        return this._histories.get(active.id);
    }

    _buildUI() {
        this._shell = new St.Widget({
            style_class: 'edgenote-shell',
            layout_manager: new Clutter.BinLayout(),
            reactive: true,
            can_focus: true,
            clip_to_allocation: false,
        });

        // ---- Collapsed Edge Pill Handle ("Tompel") ----
        this._pillShell = new St.BoxLayout({
            style_class: 'edgenote-pill-shell',
            vertical: true,
            x_expand: true,
            y_expand: true,
            x_align: Clutter.ActorAlign.FILL,
            y_align: Clutter.ActorAlign.FILL,
            reactive: false,
        });

        this._pillHandle = new St.BoxLayout({
            style_class: 'edgenote-pill-handle',
            vertical: true,
            x_expand: true,
            y_expand: true,
            x_align: Clutter.ActorAlign.CENTER,
            y_align: Clutter.ActorAlign.CENTER,
            reactive: false,
        });

        this._pillBar = new St.Widget({
            style_class: 'edgenote-pill-bar',
            x_align: Clutter.ActorAlign.CENTER,
        });

        this._pillDot = new St.Widget({
            style_class: 'edgenote-pill-dot',
            x_align: Clutter.ActorAlign.CENTER,
            visible: hasAnyContent(this._state),
        });

        this._pillHandle.add_child(this._pillBar);
        this._pillHandle.add_child(this._pillDot);
        this._pillShell.add_child(this._pillHandle);
        this._shell.add_child(this._pillShell);

        // ---- Expanded Row: [Tab Rail] + [Floating Card] ----
        this._expandedRow = new St.BoxLayout({
            style_class: 'edgenote-expanded-row',
            vertical: false,
            x_expand: true,
            y_expand: true,
            visible: false,
            opacity: 0,
        });

        // Outer Vertical Binder Tabs
        this._tabRail = new St.BoxLayout({
            style_class: 'edgenote-tab-rail',
            vertical: true,
            x_expand: false,
            y_expand: false,
            y_align: Clutter.ActorAlign.START,
            width: TAB_RAIL_WIDTH,
        });

        // Floating Rounded Card Surface
        this._cardSurface = new St.BoxLayout({
            style_class: 'edgenote-card',
            vertical: true,
            x_expand: true,
            y_expand: true,
            reactive: true,
        });

        // Slim Header (36px)
        const header = new St.BoxLayout({
            style_class: 'edgenote-header',
            vertical: false,
            x_expand: true,
            y_align: Clutter.ActorAlign.CENTER,
        });

        const titleWrap = new St.BoxLayout({
            vertical: false,
            x_expand: true,
            y_align: Clutter.ActorAlign.CENTER,
            style: 'spacing: 7px;',
        });

        this._saveDot = new St.Widget({
            style_class: 'edgenote-save-dot',
            y_align: Clutter.ActorAlign.CENTER,
        });

        this._titleLabel = new St.Label({
            text: 'Quick Note',
            style_class: 'edgenote-title',
            y_align: Clutter.ActorAlign.CENTER,
        });

        titleWrap.add_child(this._saveDot);
        titleWrap.add_child(this._titleLabel);
        header.add_child(titleWrap);

        const actions = new St.BoxLayout({
            style_class: 'edgenote-actions',
            vertical: false,
            y_align: Clutter.ActorAlign.CENTER,
        });

        this._copyBtn = this._makeIconButton('edit-copy-symbolic', 'Salin semua teks', () => this._copyAll());
        this._pinBtn = this._makeIconButton('view-pin-symbolic', 'Pin (tetap melayang)', () => this._togglePin());
        this._collapseIcon = new St.Icon({
            icon_name: 'go-next-symbolic',
            icon_size: 14,
        });
        this._collapseBtn = new St.Button({
            style_class: 'edgenote-icon-btn',
            accessible_name: 'Collapse',
            reactive: true,
            can_focus: false,
            child: this._collapseIcon,
        });
        this._collapseBtn.connect('clicked', () => this.collapse());

        actions.add_child(this._copyBtn);
        actions.add_child(this._pinBtn);
        actions.add_child(this._collapseBtn);
        header.add_child(actions);

        this._cardSurface.add_child(header);

        // Truly Scrollable Multiline Editor (Clutter.Text inside St.BoxLayout inside St.ScrollView)
        this._scrollView = new St.ScrollView({
            style_class: 'edgenote-scroll',
            x_expand: true,
            y_expand: true,
            hscrollbar_policy: St.PolicyType.NEVER,
            vscrollbar_policy: St.PolicyType.AUTOMATIC,
            overlay_scrollbars: false,
            enable_mouse_scrolling: true,
            reactive: true,
        });

        this._editorBox = new St.BoxLayout({
            style_class: 'edgenote-editor-box',
            vertical: true,
            x_expand: true,
            y_expand: false,
            reactive: true,
        });

        const editorStack = new St.Widget({
            layout_manager: new Clutter.BinLayout(),
            x_expand: true,
        });

        this._hintLabel = new St.Label({
            text: 'Tulis catatan cepat...',
            style_class: 'edgenote-hint',
            x_expand: true,
            y_align: Clutter.ActorAlign.START,
            reactive: false,
        });

        this._text = new Clutter.Text({
            editable: true,
            selectable: true,
            reactive: true,
            activatable: false,
            single_line_mode: false,
            line_wrap: true,
            line_wrap_mode: Pango.WrapMode.WORD_CHAR,
            ellipsize: Pango.EllipsizeMode.NONE,
            x_expand: true,
            y_align: Clutter.ActorAlign.START,
        });

        editorStack.add_child(this._hintLabel);
        editorStack.add_child(this._text);
        this._editorBox.add_child(editorStack);
        this._scrollView.set_child(this._editorBox);
        this._cardSurface.add_child(this._scrollView);

        this._expandedRow.add_child(this._tabRail);
        this._expandedRow.add_child(this._cardSurface);
        this._shell.add_child(this._expandedRow);

        // ---- Signal Wiring ----
        this._shell.connect('enter-event', () => this._onPillEnter());
        this._shell.connect('leave-event', () => this._onPillLeave());
        this._shell.connect('button-press-event', (_actor, event) => this._onShellButtonPress(event));

        this._scrollView.connect('button-press-event', (_actor, event) => this._onScrollAreaClick(event));
        this._editorBox.connect('button-press-event', (_actor, event) => this._onScrollAreaClick(event));

        this._text.connect('text-changed', () => this._onTextChanged());
        this._text.connect('key-press-event', (_actor, event) => this._onEditorKeyPress(event));
        this._text.connect('cursor-changed', () => this._scheduleCursorVisible());
        this._text.connect('button-press-event', () => {
            if (this._isExpanded && this._isPinned && !this._grab)
                this._acquireModal(false);
            global.stage.set_key_focus(this._text);
            return Clutter.EVENT_PROPAGATE;
        });
    }

    _makeIconButton(iconName, accessibleName, onClick) {
        const btn = new St.Button({
            style_class: 'edgenote-icon-btn',
            accessible_name: accessibleName,
            reactive: true,
            can_focus: false,
            child: new St.Icon({
                icon_name: iconName,
                icon_size: 14,
            }),
        });
        btn.connect('clicked', onClick);
        return btn;
    }

    _mountChrome() {
        if (this._chromeMounted)
            return;
        const trackFullscreen = this._settings.get_boolean('hide-in-fullscreen');
        Main.layoutManager.addChrome(this._shell, {
            affectsInputRegion: true,
            trackFullscreen,
        });
        this._chromeMounted = true;
    }

    remountChrome() {
        if (this._chromeMounted) {
            Main.layoutManager.removeChrome(this._shell);
            this._chromeMounted = false;
        }
        this._mountChrome();
        this._repositionImmediate();
    }

    setDarkTheme(isDark) {
        this._isDark = Boolean(isDark);
        this._applyTheme();
    }

    _applyTheme() {
        if (this._isDark) {
            this._shell.remove_style_class_name('edgenote-light');
            this._shell.add_style_class_name('edgenote-dark');
        } else {
            this._shell.remove_style_class_name('edgenote-dark');
            this._shell.add_style_class_name('edgenote-light');
        }

        const palette = this._isDark ? THEME_TEXT_COLORS.dark : THEME_TEXT_COLORS.light;
        const textColor = parseColor(palette.text);
        const cursorColor = parseColor(palette.cursor);
        const selBgColor = parseColor(palette.selectionBg);
        const selTextColor = parseColor(palette.selectionText);

        if (textColor)
            this._text.set_color(textColor);
        if (cursorColor)
            this._text.set_cursor_color(cursorColor);
        if (selBgColor)
            this._text.set_selection_color(selBgColor);
        if (selTextColor)
            this._text.set_selected_text_color(selTextColor);
    }

    _syncEdgeClasses() {
        const edge = this._getEdge();
        if (edge === 'left') {
            this._shell.remove_style_class_name('edgenote-edge-right');
            this._shell.add_style_class_name('edgenote-edge-left');
            this._collapseIcon.icon_name = 'go-previous-symbolic';
            if (this._expandedRow.get_first_child() === this._tabRail) {
                this._expandedRow.remove_child(this._tabRail);
                this._expandedRow.add_child(this._tabRail);
            }
        } else {
            this._shell.remove_style_class_name('edgenote-edge-left');
            this._shell.add_style_class_name('edgenote-edge-right');
            this._collapseIcon.icon_name = 'go-next-symbolic';
            if (this._expandedRow.get_first_child() !== this._tabRail) {
                this._expandedRow.remove_child(this._tabRail);
                this._expandedRow.insert_child_at_index(this._tabRail, 0);
            }
        }
    }

    applySettings() {
        if (this._savingDragSettings)
            return;
        this._syncEdgeClasses();
        this._applyFontSize();
        if (this._isExpanded)
            this._updateExpandedSize(true);
        else
            this._repositionImmediate();
    }

    _applyFontSize() {
        const size = this._settings.get_int('font-size');
        const fontDesc = Pango.FontDescription.from_string(`Sans ${size}px`);
        this._text.set_font_description(fontDesc);
        this._hintLabel.set_style(`font-size: ${size}px;`);
    }

    _getMonitor() {
        const monitors = Main.layoutManager.monitors || [];
        const savedIdx = this._settings.get_int('dock-monitor');
        if (savedIdx >= 0 && savedIdx < monitors.length)
            return monitors[savedIdx];
        return Main.layoutManager.primaryMonitor || monitors[0] || {
            x: 0,
            y: 0,
            width: 1920,
            height: 1080,
        };
    }

    _measureTextHeight(cardWidth) {
        const editorWidth = Math.max(160, cardWidth - 36);
        const [, natHeight] = this._text.get_preferred_height(editorWidth);
        const text = this._text.get_text() || '';
        const fontSize = this._settings.get_int('font-size');
        const extraLine = text.endsWith('\n') ? Math.round(fontSize * 1.55) : 0;
        return natHeight + extraLine;
    }

    _computeCurrentCardRect() {
        const monitor = this._getMonitor();
        const cardWidth = this._settings.get_int('card-width');
        const maxHeightPercent = this._settings.get_int('max-height-percent');
        const topOffsetPercent = this._settings.get_int('top-offset-percent');
        const edge = this._getEdge();

        const minHeight = computeMinCardHeight(this._state.notes.length, BASE_MIN_CARD_HEIGHT);
        const textHeight = this._measureTextHeight(cardWidth);
        const { height } = computeExpandedHeight({
            textNaturalHeight: textHeight,
            chromeHeight: HEADER_HEIGHT + EDITOR_VERTICAL_PADDING,
            monitorHeight: monitor.height,
            minHeight,
            maxHeightPercent,
        });

        return computeCardRect({
            monitor,
            topOffsetPercent,
            cardWidth,
            cardHeight: height,
            edgeMargin: EDGE_MARGIN,
            edge,
            tabRailWidth: TAB_RAIL_WIDTH,
        });
    }

    _computeCurrentPillRect(hovered = false) {
        const monitor = this._getMonitor();
        const topOffsetPercent = this._settings.get_int('top-offset-percent');
        const edge = this._getEdge();
        return computePillRect({ monitor, topOffsetPercent, hovered, edge });
    }

    _repositionImmediate() {
        this._isCollapsing = false;
        this._shell.remove_all_transitions();
        this._pillShell.remove_all_transitions();
        this._expandedRow.remove_all_transitions();

        if (this._isExpanded) {
            this._pillShell.hide();
            this._expandedRow.opacity = 255;
            this._expandedRow.show();
        } else {
            this._expandedRow.hide();
            this._pillShell.opacity = 255;
            this._pillShell.show();
        }

        const rect = this._isExpanded
            ? this._computeCurrentCardRect()
            : this._computeCurrentPillRect(this._isHovered);
        this._shell.set_position(rect.x, rect.y);
        this._shell.set_size(rect.width, rect.height);
    }

    onMonitorsChanged() {
        this._repositionImmediate();
    }

    // ---- Multi-Note Tabs ----

    _updateTitleLabel() {
        if (!this._titleLabel)
            return;
        const notes = this._state.notes;
        const idx = notes.findIndex(n => n.id === this._state.activeId);
        if (notes.length <= 1)
            this._titleLabel.set_text('Quick Note');
        else
            this._titleLabel.set_text(`Note ${idx + 1}`);
    }

    _rebuildTabRail() {
        this._tabRail.destroy_all_children();
        const notes = this._state.notes;
        const canDelete = notes.length > 1;

        notes.forEach((note, index) => {
            const isActive = note.id === this._state.activeId;
            const tabContainer = new St.BoxLayout({
                style_class: isActive
                    ? 'edgenote-tab edgenote-tab-active'
                    : 'edgenote-tab',
                vertical: true,
                x_expand: true,
                x_align: Clutter.ActorAlign.FILL,
                reactive: true,
            });

            const selectBtn = new St.Button({
                style_class: 'edgenote-tab-select',
                accessible_name: `Note ${index + 1}`,
                x_expand: true,
                y_expand: !isActive || !canDelete,
                reactive: true,
                can_focus: false,
                child: new St.Label({
                    text: String(index + 1),
                    style_class: 'edgenote-tab-label',
                    x_align: Clutter.ActorAlign.CENTER,
                    y_align: Clutter.ActorAlign.CENTER,
                }),
            });

            selectBtn.connect('clicked', () => this._switchToNote(note.id));
            selectBtn.connect('button-press-event', (_actor, event) => {
                if (canDelete && event.get_button() === Clutter.BUTTON_MIDDLE) {
                    this._deleteNoteById(note.id);
                    return Clutter.EVENT_STOP;
                }
                return Clutter.EVENT_PROPAGATE;
            });

            tabContainer.add_child(selectBtn);

            if (isActive && canDelete) {
                const closeBtn = new St.Button({
                    style_class: 'edgenote-tab-close',
                    accessible_name: `Hapus Note ${index + 1}`,
                    x_align: Clutter.ActorAlign.CENTER,
                    reactive: true,
                    can_focus: false,
                    child: new St.Icon({
                        icon_name: 'window-close-symbolic',
                        icon_size: 10,
                    }),
                });
                closeBtn.connect('clicked', () => this._deleteNoteById(note.id));
                tabContainer.add_child(closeBtn);
            }

            this._tabRail.add_child(tabContainer);
        });

        if (notes.length < MAX_NOTES) {
            const addBtn = new St.Button({
                style_class: 'edgenote-tab-add',
                accessible_name: 'Tambah Note baru',
                x_expand: true,
                reactive: true,
                can_focus: false,
                child: new St.Icon({
                    icon_name: 'list-add-symbolic',
                    icon_size: 13,
                }),
            });
            addBtn.connect('clicked', () => this._addNewNote());
            this._tabRail.add_child(addBtn);
        }

        this._updateTitleLabel();
    }

    _saveCurrentScrollPos() {
        const vadj = this._scrollView?.vadjustment;
        if (vadj && this._state?.activeId)
            this._scrollPositions.set(this._state.activeId, vadj.value);
    }

    _loadActiveNoteIntoEditor() {
        const active = getActiveNote(this._state);
        this._suppressTextSignals = true;
        try {
            this._text.set_text(active.content);
            this._hintLabel.visible = active.content.length === 0;
        } finally {
            this._suppressTextSignals = false;
        }
        this._updateTitleLabel();
        this._pillDot.visible = hasAnyContent(this._state);

        const savedScroll = this._scrollPositions.get(active.id) || 0;
        GLib.idle_add(GLib.PRIORITY_DEFAULT_IDLE, () => {
            if (this._scrollView && this._scrollView.vadjustment) {
                const vadj = this._scrollView.vadjustment;
                const maxVal = Math.max(0, vadj.upper - vadj.page_size);
                vadj.set_value(clamp(savedScroll, 0, maxVal));
            }
            return GLib.SOURCE_REMOVE;
        });
    }

    _switchToNote(noteId) {
        if (noteId === this._state.activeId) {
            global.stage.set_key_focus(this._text);
            return;
        }
        this._saveCurrentScrollPos();
        const next = setActiveNote(this._state, noteId);
        if (next === this._state)
            return;
        this._state = next;
        this._rebuildTabRail();
        this._loadActiveNoteIntoEditor();
        this._persistState();
        if (this._isExpanded) {
            this._scheduleHeightSync();
            global.stage.set_key_focus(this._text);
            this._text.set_cursor_position(-1);
        }
    }

    _addNewNote() {
        if (this._state.notes.length >= MAX_NOTES)
            return;
        this._saveCurrentScrollPos();
        const next = addNote(this._state, MAX_NOTES);
        if (next === this._state)
            return;
        this._state = next;
        const created = getActiveNote(this._state);
        this._histories.set(created.id, new UndoStack('', 100));
        this._scrollPositions.set(created.id, 0);
        this._rebuildTabRail();
        this._loadActiveNoteIntoEditor();
        this._persistState();
        if (this._isExpanded) {
            this._scheduleHeightSync();
            global.stage.set_key_focus(this._text);
            this._text.set_cursor_position(0);
        }
    }

    _deleteNoteById(noteId) {
        if (this._state.notes.length <= 1)
            return;
        const next = deleteNote(this._state, noteId);
        if (next === this._state)
            return;
        this._histories.delete(noteId);
        this._scrollPositions.delete(noteId);
        this._state = next;
        this._rebuildTabRail();
        this._loadActiveNoteIntoEditor();
        this._persistState();
        if (this._isExpanded) {
            this._scheduleHeightSync();
            global.stage.set_key_focus(this._text);
            this._text.set_cursor_position(-1);
        }
    }

    _persistState() {
        this._saveDot?.add_style_class_name('edgenote-save-dot-saving');
        this._storage.scheduleSaveState(this._state, () => {
            if (this._saveDot)
                this._saveDot.remove_style_class_name('edgenote-save-dot-saving');
        });
    }

    // ---- Expand / Collapse ----

    toggle() {
        if (this._isExpanded)
            this.collapse();
        else
            this.expand();
    }

    expand() {
        if (this._isExpanded) {
            this._acquireModal(false);
            return;
        }

        this._cancelPillDrag();
        this._isCollapsing = false;
        this._isExpanded = true;
        this._isHovered = false;
        this._pillBar.remove_style_class_name('edgenote-pill-bar-hover');

        this._shell.remove_all_transitions();
        this._pillShell.remove_all_transitions();
        this._expandedRow.remove_all_transitions();

        this._pillShell.ease({
            opacity: 0,
            duration: 90,
            mode: Clutter.AnimationMode.EASE_OUT_QUAD,
            onComplete: () => {
                if (this._isExpanded)
                    this._pillShell.hide();
            },
        });

        this._expandedRow.opacity = 0;
        this._expandedRow.show();

        const target = this._computeCurrentCardRect();
        this._shell.ease({
            x: target.x,
            y: target.y,
            width: target.width,
            height: target.height,
            duration: 240,
            mode: Clutter.AnimationMode.EASE_OUT_CUBIC,
            onComplete: () => {
                if (this._isExpanded)
                    this._scheduleHeightSync();
            },
        });

        this._expandedRow.ease({
            opacity: 255,
            duration: 180,
            delay: 60,
            mode: Clutter.AnimationMode.EASE_OUT_QUAD,
        });

        this._acquireModal(true);
    }

    collapse() {
        if (!this._isExpanded)
            return;

        this._saveCurrentScrollPos();
        this._isExpanded = false;
        this._isCollapsing = true;
        this._isHovered = false;
        this._releaseModal();

        this._shell.remove_all_transitions();
        this._pillShell.remove_all_transitions();
        this._expandedRow.remove_all_transitions();

        this._expandedRow.ease({
            opacity: 0,
            duration: 90,
            mode: Clutter.AnimationMode.EASE_OUT_QUAD,
            onStopped: () => {
                if (!this._isExpanded)
                    this._expandedRow.hide();
            },
        });

        const revealPill = () => {
            this._isCollapsing = false;
            if (this._isExpanded || !this._pillShell)
                return;
            this._expandedRow?.hide();
            this._pillShell.show();
            this._pillShell.opacity = 0;
            this._pillShell.ease({
                opacity: 255,
                duration: 110,
                mode: Clutter.AnimationMode.EASE_OUT_QUAD,
                onStopped: () => {
                    if (!this._isExpanded && this._pillShell) {
                        this._pillShell.show();
                        this._pillShell.opacity = 255;
                    }
                },
            });
        };

        const pill = this._computeCurrentPillRect(false);
        this._shell.ease({
            x: pill.x,
            y: pill.y,
            width: pill.width,
            height: pill.height,
            duration: 200,
            mode: Clutter.AnimationMode.EASE_IN_OUT_QUAD,
            onStopped: () => revealPill(),
        });
    }

    _acquireModal(moveCursorToEnd = true) {
        if (!this._grab) {
            try {
                const grab = Main.pushModal(this._shell, {
                    actionMode: Shell.ActionMode.POPUP,
                });
                if ((grab.get_seat_state() & Clutter.GrabState.KEYBOARD) === 0) {
                    Main.popModal(grab);
                } else {
                    this._grab = grab;
                    this._capturedEventId = this._shell.connect(
                        'captured-event',
                        (_actor, event) => this._onCapturedEvent(event)
                    );
                }
            } catch (err) {
                console.error('[EdgeNote] Failed to push modal grab:', err);
            }
        }

        global.stage.set_key_focus(this._text);
        if (moveCursorToEnd)
            this._text.set_cursor_position(-1);
    }

    _releaseModal() {
        if (this._capturedEventId !== 0) {
            this._shell.disconnect(this._capturedEventId);
            this._capturedEventId = 0;
        }
        if (this._grab) {
            try {
                Main.popModal(this._grab);
            } catch (err) {
                console.error('[EdgeNote] Failed to pop modal grab:', err);
            }
            this._grab = null;
        }
    }

    _onCapturedEvent(event) {
        const type = event.type();
        if (type === Clutter.EventType.BUTTON_PRESS) {
            const [evX, evY] = event.get_coords();
            const insideCard = pointInActor(this._cardSurface, evX, evY);
            const insideTabs = pointInActor(this._tabRail, evX, evY);

            if (!insideCard && !insideTabs) {
                if (this._isPinned)
                    this._releaseModal();
                else
                    this.collapse();
                return Clutter.EVENT_STOP;
            }
        }
        return Clutter.EVENT_PROPAGATE;
    }

    // ---- Collapsed Pill Hover & Dragging ----

    _ensurePillVisible() {
        if (this._isExpanded || !this._pillShell)
            return;
        this._expandedRow?.hide();
        this._pillShell.show();
        if (this._pillShell.opacity < 255)
            this._pillShell.opacity = 255;
    }

    _onPillEnter() {
        if (this._isExpanded || this._isDragging || this._isCollapsing)
            return Clutter.EVENT_PROPAGATE;

        this._ensurePillVisible();
        this._isHovered = true;
        this._pillBar.add_style_class_name('edgenote-pill-bar-hover');
        const hoverRect = this._computeCurrentPillRect(true);
        this._shell.remove_all_transitions();
        this._shell.ease({
            x: hoverRect.x,
            width: hoverRect.width,
            duration: 140,
            mode: Clutter.AnimationMode.EASE_OUT_QUAD,
        });
        return Clutter.EVENT_PROPAGATE;
    }

    _onPillLeave() {
        if (this._isExpanded || this._isDragging || this._isCollapsing)
            return Clutter.EVENT_PROPAGATE;

        this._ensurePillVisible();
        this._isHovered = false;
        this._pillBar.remove_style_class_name('edgenote-pill-bar-hover');
        const idleRect = this._computeCurrentPillRect(false);
        this._shell.remove_all_transitions();
        this._shell.ease({
            x: idleRect.x,
            width: idleRect.width,
            duration: 140,
            mode: Clutter.AnimationMode.EASE_OUT_QUAD,
        });
        return Clutter.EVENT_PROPAGATE;
    }

    _onShellButtonPress(event) {
        if (!this._isExpanded) {
            if (event.get_button() === Clutter.BUTTON_PRIMARY) {
                this._beginPillDrag(event);
                return Clutter.EVENT_STOP;
            }
            return Clutter.EVENT_PROPAGATE;
        }

        // In pinned mode after focusing another app, clicking the card re-enters edit focus
        if (this._isPinned && !this._grab) {
            const [evX, evY] = event.get_coords();
            if (pointInActor(this._cardSurface, evX, evY) || pointInActor(this._tabRail, evX, evY))
                this._acquireModal(false);
        }

        return Clutter.EVENT_PROPAGATE;
    }

    _beginPillDrag(event) {
        this._cancelPillDrag();
        this._isCollapsing = false;
        this._ensurePillVisible();

        const [startX, startY] = event.get_coords();
        this._dragState = {
            startX,
            startY,
            moved: false,
        };

        // Acquire a real compositor grab so Wayland delivers ALL motion & release
        // events across every monitor and over any Wayland/XWayland window.
        try {
            const grab = Main.pushModal(this._shell, {
                actionMode: Shell.ActionMode.POPUP,
            });
            this._dragGrab = grab;
        } catch (err) {
            console.error('[EdgeNote] Failed to acquire drag modal grab:', err);
        }

        this._dragCaptureId = this._shell.connect('captured-event', (_actor, ev) => {
            return this._onPillDragEvent(ev);
        });
    }

    _onPillDragEvent(event) {
        if (!this._dragState)
            return Clutter.EVENT_PROPAGATE;

        const type = event.type();

        if (type === Clutter.EventType.KEY_PRESS) {
            if (event.get_key_symbol() === Clutter.KEY_Escape) {
                this._cancelPillDrag();
                this._pillBar.remove_style_class_name('edgenote-pill-bar-hover');
                const orig = this._computeCurrentPillRect(false);
                this._shell.ease({
                    x: orig.x,
                    y: orig.y,
                    width: orig.width,
                    height: orig.height,
                    duration: 160,
                    mode: Clutter.AnimationMode.EASE_OUT_CUBIC,
                });
            }
            return Clutter.EVENT_STOP;
        }

        if (type === Clutter.EventType.MOTION) {
            const [evX, evY] = event.get_coords();
            const dx = evX - this._dragState.startX;
            const dy = evY - this._dragState.startY;

            if (!this._dragState.moved && Math.hypot(dx, dy) >= DRAG_THRESHOLD_PX) {
                this._dragState.moved = true;
                this._isDragging = true;
                this._shell.remove_all_transitions();
                this._ensurePillVisible();
                this._pillShell.add_style_class_name('edgenote-pill-dragging');
                this._pillBar.add_style_class_name('edgenote-pill-bar-hover');
                this._shell.set_size(PILL_WIDTH_DRAG, PILL_HEIGHT);
                try {
                    global.display.set_cursor(Meta.Cursor.MOVE_OR_RESIZE_WINDOW);
                } catch (_err) {
                    // Ignore cursor errors on headless backends
                }
            }

            if (this._dragState.moved) {
                const monitors = Main.layoutManager.monitors || [this._getMonitor()];
                const targetIdx = findMonitorIndexAtPoint(monitors, evX, evY);
                const monitor = monitors[targetIdx] || this._getMonitor();
                const nx = clamp(evX - PILL_WIDTH_DRAG / 2, monitor.x, monitor.x + monitor.width - PILL_WIDTH_DRAG);
                const ny = clamp(evY - PILL_HEIGHT / 2, monitor.y + 36, monitor.y + monitor.height - PILL_HEIGHT - 24);
                this._shell.set_position(nx, ny);
                return Clutter.EVENT_STOP;
            }
            return Clutter.EVENT_STOP;
        }

        if (type === Clutter.EventType.BUTTON_RELEASE) {
            const [evX, evY] = event.get_coords();
            const moved = this._dragState.moved;
            this._cancelPillDrag();

            if (!moved) {
                this.expand();
            } else {
                const monitors = Main.layoutManager.monitors || [this._getMonitor()];
                const monitorIdx = findMonitorIndexAtPoint(monitors, evX, evY);
                const monitor = monitors[monitorIdx] || this._getMonitor();
                const { edge, topOffsetPercent } = computeSnapFromDrag({
                    monitor,
                    pointerX: evX,
                    pointerY: evY,
                    pillHeight: PILL_HEIGHT,
                });

                this._savingDragSettings = true;
                try {
                    if (this._settings.get_int('dock-monitor') !== monitorIdx)
                        this._settings.set_int('dock-monitor', monitorIdx);
                    if (this._settings.get_string('dock-edge') !== edge)
                        this._settings.set_string('dock-edge', edge);
                    if (this._settings.get_int('top-offset-percent') !== topOffsetPercent)
                        this._settings.set_int('top-offset-percent', topOffsetPercent);
                } finally {
                    this._savingDragSettings = false;
                }

                this._syncEdgeClasses();
                this._isHovered = false;
                this._pillBar.remove_style_class_name('edgenote-pill-bar-hover');
                this._ensurePillVisible();

                const target = this._computeCurrentPillRect(false);
                this._shell.remove_all_transitions();
                this._shell.ease({
                    x: target.x,
                    y: target.y,
                    width: target.width,
                    height: target.height,
                    duration: 180,
                    mode: Clutter.AnimationMode.EASE_OUT_CUBIC,
                });
            }
            return Clutter.EVENT_STOP;
        }

        return Clutter.EVENT_STOP;
    }

    _cancelPillDrag() {
        if (this._dragCaptureId !== 0 && this._shell) {
            this._shell.disconnect(this._dragCaptureId);
            this._dragCaptureId = 0;
        }
        if (this._dragGrab) {
            try {
                Main.popModal(this._dragGrab);
            } catch (err) {
                console.error('[EdgeNote] Failed to pop drag modal grab:', err);
            }
            this._dragGrab = null;
        }
        this._dragState = null;
        if (this._isDragging) {
            this._isDragging = false;
            this._pillShell?.remove_style_class_name('edgenote-pill-dragging');
            try {
                global.display.set_cursor(Meta.Cursor.DEFAULT);
            } catch (_err) {
                // Ignore cursor errors on headless backends
            }
        }
    }

    // ---- Editor Interaction, Clipboard & Scroll Tracking ----

    _onScrollAreaClick(event) {
        const source = event.get_source();
        if (source === this._scrollView || source === this._editorBox) {
            if (this._isExpanded && this._isPinned && !this._grab)
                this._acquireModal(false);
            global.stage.set_key_focus(this._text);
            this._text.set_cursor_position(-1);
        }
        return Clutter.EVENT_PROPAGATE;
    }

    _scheduleCursorVisible() {
        if (this._cursorIdleId !== 0)
            return;
        this._cursorIdleId = GLib.idle_add(GLib.PRIORITY_DEFAULT_IDLE, () => {
            this._cursorIdleId = 0;
            this._ensureCursorVisible();
            return GLib.SOURCE_REMOVE;
        });
    }

    _ensureCursorVisible() {
        if (!this._isExpanded || !this._text || !this._scrollView)
            return;
        const vadj = this._scrollView.vadjustment;
        if (!vadj || vadj.upper <= vadj.page_size)
            return;

        const pos = this._text.get_cursor_position();
        const [ok, _cx, cy, lineH] = this._text.position_to_coords(pos);
        if (!ok)
            return;

        // Account for top padding of _editorBox (~10px)
        const caretTop = cy + 10;
        const caretBottom = caretTop + Math.max(16, lineH);
        const viewTop = vadj.value;
        const viewBottom = viewTop + vadj.page_size;
        const maxVal = Math.max(0, vadj.upper - vadj.page_size);

        if (caretTop < viewTop + 6)
            vadj.set_value(clamp(caretTop - 10, 0, maxVal));
        else if (caretBottom > viewBottom - 6)
            vadj.set_value(clamp(caretBottom - vadj.page_size + 14, 0, maxVal));
    }

    _onEditorKeyPress(event) {
        const symbol = event.get_key_symbol();
        const state = event.get_state();
        const ctrl = (state & Clutter.ModifierType.CONTROL_MASK) !== 0;
        const shift = (state & Clutter.ModifierType.SHIFT_MASK) !== 0;

        if (symbol === Clutter.KEY_Escape) {
            if (this._isPinned)
                this._releaseModal();
            else
                this.collapse();
            return Clutter.EVENT_STOP;
        }

        if (symbol === Clutter.KEY_Tab && !ctrl) {
            this._text.delete_selection();
            this._text.insert_text('  ', this._text.get_cursor_position());
            return Clutter.EVENT_STOP;
        }

        // Scroll with PageUp / PageDown
        if (symbol === Clutter.KEY_Page_Up || symbol === Clutter.KEY_Page_Down) {
            const vadj = this._scrollView.vadjustment;
            if (vadj && vadj.upper > vadj.page_size) {
                const delta = Math.round(vadj.page_size * 0.85) * (symbol === Clutter.KEY_Page_Down ? 1 : -1);
                const maxVal = Math.max(0, vadj.upper - vadj.page_size);
                vadj.set_value(clamp(vadj.value + delta, 0, maxVal));
                return Clutter.EVENT_STOP;
            }
        }

        if (ctrl) {
            // Select all
            if (symbol === Clutter.KEY_a || symbol === Clutter.KEY_A) {
                this._text.set_selection(0, -1);
                return Clutter.EVENT_STOP;
            }

            // Copy selection
            if (symbol === Clutter.KEY_c || symbol === Clutter.KEY_C) {
                const sel = this._text.get_selection();
                if (sel && sel.length > 0)
                    St.Clipboard.get_default().set_text(St.ClipboardType.CLIPBOARD, sel);
                return Clutter.EVENT_STOP;
            }

            // Cut selection
            if (symbol === Clutter.KEY_x || symbol === Clutter.KEY_X) {
                const sel = this._text.get_selection();
                if (sel && sel.length > 0) {
                    St.Clipboard.get_default().set_text(St.ClipboardType.CLIPBOARD, sel);
                    this._text.delete_selection();
                }
                return Clutter.EVENT_STOP;
            }

            // Paste clipboard
            if (symbol === Clutter.KEY_v || symbol === Clutter.KEY_V) {
                St.Clipboard.get_default().get_text(St.ClipboardType.CLIPBOARD, (_cb, clipText) => {
                    if (!clipText || !this._text)
                        return;
                    this._text.delete_selection();
                    this._text.insert_text(clipText, this._text.get_cursor_position());
                    this._scheduleCursorVisible();
                });
                return Clutter.EVENT_STOP;
            }

            // Undo / Redo (per-note)
            if (symbol === Clutter.KEY_z || symbol === Clutter.KEY_Z) {
                const history = this._getActiveHistory();
                const next = shift ? history.redo() : history.undo();
                if (next !== null)
                    this._applyHistorySnapshot(next);
                return Clutter.EVENT_STOP;
            }

            if (symbol === Clutter.KEY_y || symbol === Clutter.KEY_Y) {
                const history = this._getActiveHistory();
                const next = history.redo();
                if (next !== null)
                    this._applyHistorySnapshot(next);
                return Clutter.EVENT_STOP;
            }

            // Multi-note tab shortcuts
            if (symbol === Clutter.KEY_t || symbol === Clutter.KEY_T || symbol === Clutter.KEY_n || symbol === Clutter.KEY_N) {
                this._addNewNote();
                return Clutter.EVENT_STOP;
            }

            if (symbol === Clutter.KEY_w || symbol === Clutter.KEY_W) {
                if (this._state.notes.length > 1)
                    this._deleteNoteById(this._state.activeId);
                return Clutter.EVENT_STOP;
            }

            if (symbol >= Clutter.KEY_1 && symbol <= Clutter.KEY_9) {
                const targetIndex = symbol - Clutter.KEY_1;
                if (targetIndex < this._state.notes.length)
                    this._switchToNote(this._state.notes[targetIndex].id);
                return Clutter.EVENT_STOP;
            }
        }

        return Clutter.EVENT_PROPAGATE;
    }

    _applyHistorySnapshot(text) {
        this._suppressHistory = true;
        try {
            this._text.set_text(text);
            this._text.set_cursor_position(-1);
        } finally {
            this._suppressHistory = false;
        }
    }

    _onTextChanged() {
        if (this._suppressTextSignals)
            return;

        const text = this._text.get_text() || '';
        this._hintLabel.visible = text.length === 0;

        if (!this._suppressHistory)
            this._getActiveHistory().push(text);

        this._state = updateNoteContent(this._state, this._state.activeId, text);
        this._pillDot.visible = hasAnyContent(this._state);
        this._persistState();

        if (this._isExpanded) {
            this._scheduleHeightSync();
            this._scheduleCursorVisible();
        }
    }

    _scheduleHeightSync() {
        if (this._heightIdleId !== 0)
            return;
        this._heightIdleId = GLib.idle_add(GLib.PRIORITY_DEFAULT_IDLE, () => {
            this._heightIdleId = 0;
            if (this._isExpanded)
                this._updateExpandedSize(true);
            return GLib.SOURCE_REMOVE;
        });
    }

    _updateExpandedSize(animate) {
        const target = this._computeCurrentCardRect();
        const deltaH = Math.abs(this._shell.height - target.height);
        const deltaW = Math.abs(this._shell.width - target.width);
        const deltaX = Math.abs(this._shell.x - target.x);
        const deltaY = Math.abs(this._shell.y - target.y);

        if (deltaH < 2 && deltaW < 2 && deltaX < 2 && deltaY < 2)
            return;

        if (animate) {
            this._shell.ease({
                x: target.x,
                y: target.y,
                width: target.width,
                height: target.height,
                duration: 130,
                mode: Clutter.AnimationMode.EASE_OUT_QUAD,
                onComplete: () => this._scheduleCursorVisible(),
            });
        } else {
            this._shell.set_position(target.x, target.y);
            this._shell.set_size(target.width, target.height);
            this._scheduleCursorVisible();
        }
    }

    _togglePin() {
        this._isPinned = !this._isPinned;
        if (this._isPinned)
            this._pinBtn.add_style_class_name('edgenote-icon-btn-pinned');
        else
            this._pinBtn.remove_style_class_name('edgenote-icon-btn-pinned');
    }

    _copyAll() {
        const text = this._text.get_text() || '';
        St.Clipboard.get_default().set_text(St.ClipboardType.CLIPBOARD, text);

        this._titleLabel.set_text('Disalin!');
        if (this._copyTimerId !== 0) {
            GLib.source_remove(this._copyTimerId);
            this._copyTimerId = 0;
        }
        this._copyTimerId = GLib.timeout_add(GLib.PRIORITY_DEFAULT, 1100, () => {
            this._copyTimerId = 0;
            this._updateTitleLabel();
            return GLib.SOURCE_REMOVE;
        });
    }

    destroy() {
        this._cancelPillDrag();

        if (this._heightIdleId !== 0) {
            GLib.source_remove(this._heightIdleId);
            this._heightIdleId = 0;
        }
        if (this._cursorIdleId !== 0) {
            GLib.source_remove(this._cursorIdleId);
            this._cursorIdleId = 0;
        }
        if (this._copyTimerId !== 0) {
            GLib.source_remove(this._copyTimerId);
            this._copyTimerId = 0;
        }

        this._releaseModal();

        if (this._chromeMounted && this._shell) {
            Main.layoutManager.removeChrome(this._shell);
            this._chromeMounted = false;
        }
        if (this._shell) {
            this._shell.destroy();
            this._shell = null;
        }
        this._saveDot = null;
        this._titleLabel = null;
        this._text = null;
        this._hintLabel = null;
        this._scrollView = null;
        this._editorBox = null;
        this._tabRail = null;
        this._cardSurface = null;
        this._pillShell = null;
    }
}
