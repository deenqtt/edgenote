import Gio from 'gi://Gio';
import GLib from 'gi://GLib';

import { createInitialState, normalizeState } from './notes.js';

const DEFAULT_DEBOUNCE_MS = 400;

/**
 * Atomic local JSON persistence for EdgeNote (multi-note support).
 * Writes to ~/.local/share/edgenote/notes.json by default using
 * GLib.file_set_contents (temp file + atomic rename on POSIX).
 *
 * Automatically migrates legacy ~/.local/share/edgenote/note.txt into Note 1
 * on first launch when notes.json does not yet exist.
 */
export class NoteStorage {
    constructor({ filePath = null, legacyFilePath = null, debounceMs = DEFAULT_DEBOUNCE_MS } = {}) {
        const baseDir = GLib.build_filenamev([GLib.get_user_data_dir(), 'edgenote']);
        this._filePath = filePath || GLib.build_filenamev([baseDir, 'notes.json']);
        this._legacyFilePath = legacyFilePath !== null
            ? legacyFilePath
            : GLib.build_filenamev([GLib.path_get_dirname(this._filePath), 'note.txt']);
        this._debounceMs = debounceMs;
        this._timeoutId = 0;
        this._pendingPayload = null;
        this._pendingCallback = null;
    }

    get filePath() {
        return this._filePath;
    }

    _readUtf8(path) {
        if (!path)
            return null;
        const file = Gio.File.new_for_path(path);
        if (!file.query_exists(null))
            return null;
        const [ok, bytes] = file.load_contents(null);
        if (!ok)
            return null;
        return new TextDecoder('utf-8').decode(bytes);
    }

    loadState() {
        try {
            const rawJson = this._readUtf8(this._filePath);
            if (rawJson !== null) {
                const parsed = JSON.parse(rawJson);
                return normalizeState(parsed);
            }
        } catch (err) {
            console.error(`[EdgeNote] Failed to load notes from ${this._filePath}:`, err);
        }

        // Seamless one-time migration from legacy note.txt
        try {
            const legacyText = this._readUtf8(this._legacyFilePath);
            if (legacyText !== null) {
                const migrated = createInitialState(legacyText);
                this.saveStateNow(migrated);
                return migrated;
            }
        } catch (err) {
            console.error(`[EdgeNote] Failed to migrate legacy note from ${this._legacyFilePath}:`, err);
        }

        return createInitialState('');
    }

    saveStateNow(state) {
        const normalized = normalizeState(state);
        const serialized = JSON.stringify(normalized, null, 2);
        const dirPath = GLib.path_get_dirname(this._filePath);
        GLib.mkdir_with_parents(dirPath, 0o700);
        const bytes = new TextEncoder().encode(serialized);
        GLib.file_set_contents(this._filePath, bytes);
    }

    scheduleSaveState(state, onSaved = null) {
        this._pendingPayload = normalizeState(state);
        this._pendingCallback = onSaved;

        if (this._timeoutId !== 0) {
            GLib.source_remove(this._timeoutId);
            this._timeoutId = 0;
        }

        this._timeoutId = GLib.timeout_add(GLib.PRIORITY_DEFAULT, this._debounceMs, () => {
            this._timeoutId = 0;
            this._commitPending();
            return GLib.SOURCE_REMOVE;
        });
    }

    flush() {
        if (this._timeoutId !== 0) {
            GLib.source_remove(this._timeoutId);
            this._timeoutId = 0;
        }
        this._commitPending();
    }

    _commitPending() {
        if (this._pendingPayload === null)
            return;
        const payload = this._pendingPayload;
        const cb = this._pendingCallback;
        this._pendingPayload = null;
        this._pendingCallback = null;

        try {
            this.saveStateNow(payload);
            if (typeof cb === 'function')
                cb(true);
        } catch (err) {
            console.error(`[EdgeNote] Failed to save notes to ${this._filePath}:`, err);
            if (typeof cb === 'function')
                cb(false, err);
        }
    }

    destroy() {
        this.flush();
    }
}
