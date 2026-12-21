import Clutter from 'gi://Clutter';
import GLib from 'gi://GLib';
import Pango from 'gi://Pango';
import Shell from 'gi://Shell';
import St from 'gi://St';
import * as Main from 'resource:///org/gnome/shell/ui/main.js';

import { UndoStack } from '../lib/history.js';
import {
    computeCardRect,
    computeExpandedHeight,
    computePillRect,
} from '../lib/layout.js';

const HEADER_HEIGHT = 36;
const EDITOR_VERTICAL_PADDING = 28; // top + bottom padding + slight breathing room
const MIN_CARD_HEIGHT = 140;
const RIGHT_MARGIN = 10;

export class EdgeNoteOverlay {
    constructor({ settings, storage, isDark }) {
        this._settings = settings;
        this._storage = storage;
        this._isDark = Boolean(isDark);

        this._isExpanded = false;
        this._isPinned = false;
        this._isHovered = false;
        this._grab = null;
        this._capturedEventId = 0;
        this._suppressHistory = false;
        this._heightIdleId = 0;
        this._copyTimerId = 0;
        this._chromeMounted = false;

        const initialText = this._storage.load();
        this._history = new UndoStack(initialText, 100);

        this._buildUI(initialText);
        this._mountChrome();
        this._applyTheme();
        this._applyFontSize();
        this._repositionImmediate();
    }

    _buildUI(initialText) {
        this._shell = new St.Widget({
            style_class: 'edgenote-shell edgenote-shell-collapsed',
            layout_manager: new Clutter.BinLayout(),
            reactive: true,
            can_focus: true,
            clip_to_allocation: true,
        });

        // ---- Collapsed Edge Pill Handle ----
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
            visible: initialText.trim().length > 0,
        });

        this._pillHandle.add_child(this._pillBar);
        this._pillHandle.add_child(this._pillDot);
        this._shell.add_child(this._pillHandle);

        // ---- Expanded Floating Card ----
        this._cardBox = new St.BoxLayout({
            vertical: true,
            x_expand: true,
            y_expand: true,
            visible: false,
            opacity: 0,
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
        this._collapseBtn = this._makeIconButton('go-next-symbolic', 'Collapse', () => this.collapse());

        actions.add_child(this._copyBtn);
        actions.add_child(this._pinBtn);
        actions.add_child(this._collapseBtn);
        header.add_child(actions);

        this._cardBox.add_child(header);

        // Scrollable Multiline Editor
        this._scrollView = new St.ScrollView({
            style_class: 'edgenote-scroll',
            x_expand: true,
            y_expand: true,
            hscrollbar_policy: St.PolicyType.NEVER,
            vscrollbar_policy: St.PolicyType.AUTOMATIC,
            overlay_scrollbars: true,
        });

        const editorContainer = new St.BoxLayout({
            vertical: true,
            x_expand: true,
            y_expand: true,
        });

        this._entry = new St.Entry({
            style_class: 'edgenote-entry',
            can_focus: true,
            x_expand: true,
            y_expand: true,
            hint_text: 'Tulis catatan cepat...',
            text: initialText,
        });

        const ct = this._entry.clutter_text;
        ct.single_line_mode = false;
        ct.activatable = false;
        ct.line_wrap = true;
        ct.line_wrap_mode = Pango.WrapMode.WORD_CHAR;
        ct.ellipsize = Pango.EllipsizeMode.NONE;

        editorContainer.add_child(this._entry);
        this._scrollView.set_child(editorContainer);
        this._cardBox.add_child(this._scrollView);

        this._shell.add_child(this._cardBox);

        // ---- Signal Wiring ----
        this._shell.connect('enter-event', () => this._onPillEnter());
        this._shell.connect('leave-event', () => this._onPillLeave());
        this._shell.connect('button-press-event', () => this._onShellButtonPress());

        ct.connect('text-changed', () => this._onTextChanged());
        ct.connect('key-press-event', (_actor, event) => this._onEditorKeyPress(event));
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
    }

    applySettings() {
        this._applyFontSize();
        if (this._isExpanded)
            this._updateExpandedSize(true);
        else
            this._repositionImmediate();
    }

    _applyFontSize() {
        const size = this._settings.get_int('font-size');
        this._entry.set_style(`font-size: ${size}px;`);
    }

    _getMonitor() {
        return Main.layoutManager.primaryMonitor || Main.layoutManager.monitors[0] || {
            x: 0,
            y: 0,
            width: 1920,
            height: 1080,
        };
    }

    _measureTextHeight(cardWidth) {
        const ct = this._entry.clutter_text;
        const editorWidth = Math.max(180, cardWidth - 32);
        const [, natHeight] = ct.get_preferred_height(editorWidth);
        const text = this._entry.get_text() || '';
        const fontSize = this._settings.get_int('font-size');
        const extraLine = text.endsWith('\n') ? Math.round(fontSize * 1.55) : 0;
        return natHeight + extraLine;
    }

    _computeCurrentCardRect() {
        const monitor = this._getMonitor();
        const cardWidth = this._settings.get_int('card-width');
        const maxHeightPercent = this._settings.get_int('max-height-percent');
        const topOffsetPercent = this._settings.get_int('top-offset-percent');

        const textHeight = this._measureTextHeight(cardWidth);
        const { height } = computeExpandedHeight({
            textNaturalHeight: textHeight,
            chromeHeight: HEADER_HEIGHT + EDITOR_VERTICAL_PADDING,
            monitorHeight: monitor.height,
            minHeight: MIN_CARD_HEIGHT,
            maxHeightPercent,
        });

        return computeCardRect({
            monitor,
            topOffsetPercent,
            cardWidth,
            cardHeight: height,
            rightMargin: RIGHT_MARGIN,
        });
    }

    _computeCurrentPillRect(hovered = false) {
        const monitor = this._getMonitor();
        const topOffsetPercent = this._settings.get_int('top-offset-percent');
        return computePillRect({ monitor, topOffsetPercent, hovered });
    }

    _repositionImmediate() {
        this._shell.remove_all_transitions();
        const rect = this._isExpanded
            ? this._computeCurrentCardRect()
            : this._computeCurrentPillRect(this._isHovered);
        this._shell.set_position(rect.x, rect.y);
        this._shell.set_size(rect.width, rect.height);
    }

    onMonitorsChanged() {
        this._repositionImmediate();
    }

    toggle() {
        if (this._isExpanded)
            this.collapse();
        else
            this.expand();
    }

    expand() {
        if (this._isExpanded) {
            this._acquireModal();
            return;
        }

        this._isExpanded = true;
        this._isHovered = false;
        this._pillBar.remove_style_class_name('edgenote-pill-bar-hover');

        this._shell.remove_all_transitions();
        this._pillHandle.remove_all_transitions();
        this._cardBox.remove_all_transitions();

        this._shell.remove_style_class_name('edgenote-shell-collapsed');
        this._shell.add_style_class_name('edgenote-shell-expanded');

        this._pillHandle.ease({
            opacity: 0,
            duration: 100,
            mode: Clutter.AnimationMode.EASE_OUT_QUAD,
            onComplete: () => {
                if (this._isExpanded)
                    this._pillHandle.hide();
            },
        });

        this._cardBox.opacity = 0;
        this._cardBox.show();

        const target = this._computeCurrentCardRect();
        this._shell.ease({
            x: target.x,
            y: target.y,
            width: target.width,
            height: target.height,
            duration: 260,
            mode: Clutter.AnimationMode.EASE_OUT_CUBIC,
            onComplete: () => {
                if (this._isExpanded)
                    this._scheduleHeightSync();
            },
        });

        this._cardBox.ease({
            opacity: 255,
            duration: 180,
            delay: 70,
            mode: Clutter.AnimationMode.EASE_OUT_QUAD,
        });

        this._acquireModal();
    }

    collapse() {
        if (!this._isExpanded)
            return;

        this._isExpanded = false;
        this._isHovered = false;
        this._releaseModal();

        this._shell.remove_all_transitions();
        this._pillHandle.remove_all_transitions();
        this._cardBox.remove_all_transitions();

        this._cardBox.ease({
            opacity: 0,
            duration: 90,
            mode: Clutter.AnimationMode.EASE_OUT_QUAD,
            onComplete: () => {
                if (!this._isExpanded)
                    this._cardBox.hide();
            },
        });

        const pill = this._computeCurrentPillRect(false);
        this._shell.ease({
            x: pill.x,
            y: pill.y,
            width: pill.width,
            height: pill.height,
            duration: 200,
            mode: Clutter.AnimationMode.EASE_IN_OUT_QUAD,
            onComplete: () => {
                if (this._isExpanded)
                    return;
                this._shell.remove_style_class_name('edgenote-shell-expanded');
                this._shell.add_style_class_name('edgenote-shell-collapsed');
                this._pillHandle.opacity = 0;
                this._pillHandle.show();
                this._pillHandle.ease({
                    opacity: 255,
                    duration: 110,
                    mode: Clutter.AnimationMode.EASE_OUT_QUAD,
                });
            },
        });
    }

    _acquireModal() {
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

        const ct = this._entry.clutter_text;
        global.stage.set_key_focus(ct);
        ct.set_cursor_position(-1);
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
            const [sx, sy] = this._shell.get_transformed_position();
            const [sw, sh] = this._shell.get_transformed_size();
            const inside = evX >= sx && evX <= sx + sw && evY >= sy && evY <= sy + sh;

            if (!inside) {
                if (this._isPinned)
                    this._releaseModal();
                else
                    this.collapse();
                return Clutter.EVENT_STOP;
            }
        }
        return Clutter.EVENT_PROPAGATE;
    }

    _onPillEnter() {
        if (this._isExpanded)
            return Clutter.EVENT_PROPAGATE;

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
        if (this._isExpanded)
            return Clutter.EVENT_PROPAGATE;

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

    _onShellButtonPress() {
        if (!this._isExpanded) {
            this.expand();
            return Clutter.EVENT_STOP;
        }

        // In pinned mode after focusing another app, clicking the card re-enters edit focus
        if (this._isPinned && !this._grab)
            this._acquireModal();

        return Clutter.EVENT_PROPAGATE;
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
            const ct = this._entry.clutter_text;
            ct.delete_selection();
            ct.insert_text('  ', ct.get_cursor_position());
            return Clutter.EVENT_STOP;
        }

        if (ctrl && (symbol === Clutter.KEY_z || symbol === Clutter.KEY_Z)) {
            const next = shift ? this._history.redo() : this._history.undo();
            if (next !== null)
                this._applyHistorySnapshot(next);
            return Clutter.EVENT_STOP;
        }

        if (ctrl && (symbol === Clutter.KEY_y || symbol === Clutter.KEY_Y)) {
            const next = this._history.redo();
            if (next !== null)
                this._applyHistorySnapshot(next);
            return Clutter.EVENT_STOP;
        }

        return Clutter.EVENT_PROPAGATE;
    }

    _applyHistorySnapshot(text) {
        this._suppressHistory = true;
        try {
            this._entry.set_text(text);
            this._entry.clutter_text.set_cursor_position(-1);
        } finally {
            this._suppressHistory = false;
        }
    }

    _onTextChanged() {
        const text = this._entry.get_text() || '';
        if (!this._suppressHistory)
            this._history.push(text);

        this._pillDot.visible = text.trim().length > 0;

        this._saveDot.add_style_class_name('edgenote-save-dot-saving');
        this._storage.scheduleSave(text, () => {
            if (this._saveDot)
                this._saveDot.remove_style_class_name('edgenote-save-dot-saving');
        });

        if (this._isExpanded)
            this._scheduleHeightSync();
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
        const deltaY = Math.abs(this._shell.y - target.y);

        if (deltaH < 2 && deltaW < 2 && deltaY < 2)
            return;

        if (animate) {
            this._shell.ease({
                x: target.x,
                y: target.y,
                width: target.width,
                height: target.height,
                duration: 130,
                mode: Clutter.AnimationMode.EASE_OUT_QUAD,
            });
        } else {
            this._shell.set_position(target.x, target.y);
            this._shell.set_size(target.width, target.height);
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
        const text = this._entry.get_text() || '';
        St.Clipboard.get_default().set_text(St.ClipboardType.CLIPBOARD, text);

        this._titleLabel.set_text('Disalin!');
        if (this._copyTimerId !== 0) {
            GLib.source_remove(this._copyTimerId);
            this._copyTimerId = 0;
        }
        this._copyTimerId = GLib.timeout_add(GLib.PRIORITY_DEFAULT, 1100, () => {
            this._copyTimerId = 0;
            if (this._titleLabel)
                this._titleLabel.set_text('Quick Note');
            return GLib.SOURCE_REMOVE;
        });
    }

    destroy() {
        if (this._heightIdleId !== 0) {
            GLib.source_remove(this._heightIdleId);
            this._heightIdleId = 0;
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
        this._entry = null;
    }
}
