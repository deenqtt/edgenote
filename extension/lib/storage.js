import Gio from 'gi://Gio';
import GLib from 'gi://GLib';

const DEFAULT_DEBOUNCE_MS = 400;

/**
 * Atomic local plain-text persistence for EdgeNote.
 * Writes to ~/.local/share/edgenote/note.txt by default using
 * GLib.file_set_contents (temp file + atomic rename on POSIX).
 */
export class NoteStorage {
    constructor({ filePath = null, debounceMs = DEFAULT_DEBOUNCE_MS } = {}) {
        this._filePath = filePath || GLib.build_filenamev([
            GLib.get_user_data_dir(),
            'edgenote',
            'note.txt',
        ]);
        this._debounceMs = debounceMs;
        this._timeoutId = 0;
        this._pendingText = null;
        this._pendingCallback = null;
    }

    get filePath() {
        return this._filePath;
    }

    load() {
        try {
            const file = Gio.File.new_for_path(this._filePath);
            if (!file.query_exists(null))
                return '';
            const [ok, bytes] = file.load_contents(null);
            if (!ok)
                return '';
            return new TextDecoder('utf-8').decode(bytes);
        } catch (err) {
            console.error(`[EdgeNote] Failed to load note from ${this._filePath}:`, err);
            return '';
        }
    }

    saveNow(text) {
        const value = String(text ?? '');
        const dirPath = GLib.path_get_dirname(this._filePath);
        GLib.mkdir_with_parents(dirPath, 0o700);
        const bytes = new TextEncoder().encode(value);
        GLib.file_set_contents(this._filePath, bytes);
    }

    scheduleSave(text, onSaved = null) {
        this._pendingText = String(text ?? '');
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
        if (this._pendingText === null)
            return;
        const text = this._pendingText;
        const cb = this._pendingCallback;
        this._pendingText = null;
        this._pendingCallback = null;

        try {
            this.saveNow(text);
            if (typeof cb === 'function')
                cb(true);
        } catch (err) {
            console.error(`[EdgeNote] Failed to save note to ${this._filePath}:`, err);
            if (typeof cb === 'function')
                cb(false, err);
        }
    }

    destroy() {
        this.flush();
    }
}
