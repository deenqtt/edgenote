/**
 * Bounded plain-text undo/redo snapshot stack.
 * Pure ESM (no GNOME/GI dependencies) for fast unit testing.
 */
export class UndoStack {
    constructor(initialText = '', maxEntries = 100) {
        this._maxEntries = Math.max(2, maxEntries);
        this._entries = [String(initialText)];
        this._index = 0;
    }

    current() {
        return this._entries[this._index];
    }

    canUndo() {
        return this._index > 0;
    }

    canRedo() {
        return this._index < this._entries.length - 1;
    }

    push(text) {
        const value = String(text);
        if (value === this._entries[this._index])
            return;

        // Discard any redo branch ahead of current cursor
        if (this._index < this._entries.length - 1)
            this._entries.splice(this._index + 1);

        this._entries.push(value);

        if (this._entries.length > this._maxEntries) {
            const overflow = this._entries.length - this._maxEntries;
            this._entries.splice(0, overflow);
        }

        this._index = this._entries.length - 1;
    }

    undo() {
        if (!this.canUndo())
            return null;
        this._index -= 1;
        return this._entries[this._index];
    }

    redo() {
        if (!this.canRedo())
            return null;
        this._index += 1;
        return this._entries[this._index];
    }

    reset(text = '') {
        this._entries = [String(text)];
        this._index = 0;
    }
}
