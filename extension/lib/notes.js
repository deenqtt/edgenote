/**
 * Pure multi-note collection state helpers for EdgeNote.
 * Pure ESM (no GNOME/GI dependencies) so tab operations are unit-tested cleanly.
 */

export const MAX_NOTES = 12;

export function createInitialState(legacyText = '') {
    return {
        version: 2,
        activeId: 'note-1',
        notes: [
            {
                id: 'note-1',
                content: String(legacyText ?? ''),
            },
        ],
    };
}

export function normalizeState(raw) {
    if (!raw || typeof raw !== 'object' || !Array.isArray(raw.notes) || raw.notes.length === 0)
        return createInitialState('');

    const seen = new Set();
    const notes = [];
    for (let i = 0; i < raw.notes.length && notes.length < MAX_NOTES; i++) {
        const item = raw.notes[i];
        if (!item || typeof item !== 'object')
            continue;
        let id = typeof item.id === 'string' && item.id.trim() ? item.id.trim() : `note-${i + 1}`;
        while (seen.has(id))
            id = `${id}-${notes.length + 1}`;
        seen.add(id);
        notes.push({
            id,
            content: String(item.content ?? ''),
        });
    }

    if (notes.length === 0)
        return createInitialState('');

    const activeId = seen.has(raw.activeId) ? raw.activeId : notes[0].id;
    return {
        version: 2,
        activeId,
        notes,
    };
}

function nextNoteId(notes) {
    const existing = new Set(notes.map(n => n.id));
    let n = notes.length + 1;
    while (existing.has(`note-${n}`))
        n += 1;
    return `note-${n}`;
}

export function getActiveNote(state) {
    return state.notes.find(n => n.id === state.activeId) || state.notes[0];
}

export function addNote(state, maxNotes = MAX_NOTES) {
    if (state.notes.length >= maxNotes)
        return state;
    const id = nextNoteId(state.notes);
    return {
        version: 2,
        activeId: id,
        notes: [...state.notes, { id, content: '' }],
    };
}

export function deleteNote(state, id) {
    if (state.notes.length <= 1)
        return state;
    const idx = state.notes.findIndex(n => n.id === id);
    if (idx === -1)
        return state;

    const nextNotes = state.notes.filter(n => n.id !== id);
    let nextActiveId = state.activeId;
    if (state.activeId === id) {
        const fallbackIdx = Math.min(idx, nextNotes.length - 1);
        nextActiveId = nextNotes[fallbackIdx].id;
    }

    return {
        version: 2,
        activeId: nextActiveId,
        notes: nextNotes,
    };
}

export function setActiveNote(state, id) {
    if (!state.notes.some(n => n.id === id))
        return state;
    if (state.activeId === id)
        return state;
    return {
        ...state,
        activeId: id,
    };
}

export function updateNoteContent(state, id, content) {
    const value = String(content ?? '');
    let changed = false;
    const notes = state.notes.map(n => {
        if (n.id !== id)
            return n;
        if (n.content === value)
            return n;
        changed = true;
        return { ...n, content: value };
    });
    if (!changed)
        return state;
    return {
        ...state,
        notes,
    };
}

export function hasAnyContent(state) {
    return state.notes.some(n => n.content.trim().length > 0);
}
