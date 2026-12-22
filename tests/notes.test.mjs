import test from 'node:test';
import assert from 'node:assert/strict';
import {
    MAX_NOTES,
    createInitialState,
    normalizeState,
    getActiveNote,
    addNote,
    deleteNote,
    setActiveNote,
    updateNoteContent,
    hasAnyContent,
} from '../extension/lib/notes.js';

test('createInitialState creates a single note-1 with legacy text', () => {
    const s = createInitialState('hello');
    assert.equal(s.version, 2);
    assert.equal(s.activeId, 'note-1');
    assert.equal(s.notes.length, 1);
    assert.equal(getActiveNote(s).content, 'hello');
});

test('normalizeState repairs empty, corrupt, or invalid activeId inputs', () => {
    assert.equal(normalizeState(null).notes.length, 1);
    assert.equal(normalizeState({ notes: [] }).notes.length, 1);

    const fixed = normalizeState({
        activeId: 'missing',
        notes: [
            { id: 'a', content: 'one' },
            { id: 'a', content: 'dup' },
        ],
    });
    assert.equal(fixed.notes.length, 2);
    assert.notEqual(fixed.notes[0].id, fixed.notes[1].id);
    assert.equal(fixed.activeId, 'a');
});

test('addNote appends a new active note up to MAX_NOTES', () => {
    let s = createInitialState('first');
    s = addNote(s);
    assert.equal(s.notes.length, 2);
    assert.equal(s.activeId, 'note-2');
    assert.equal(getActiveNote(s).content, '');

    for (let i = 0; i < MAX_NOTES + 5; i++)
        s = addNote(s);
    assert.equal(s.notes.length, MAX_NOTES);
});

test('deleteNote removes targeted note and never leaves zero notes', () => {
    let s = createInitialState('n1');
    s = addNote(s);
    s = updateNoteContent(s, s.activeId, 'n2');
    s = addNote(s);
    s = updateNoteContent(s, s.activeId, 'n3');

    // Delete active last tab -> falls back to previous tab
    s = deleteNote(s, 'note-3');
    assert.equal(s.notes.length, 2);
    assert.equal(s.activeId, 'note-2');

    // Delete first tab while second is active -> keeps second active
    s = deleteNote(s, 'note-1');
    assert.equal(s.notes.length, 1);
    assert.equal(s.activeId, 'note-2');

    // Deleting the last remaining tab is a no-op
    const unchanged = deleteNote(s, 'note-2');
    assert.equal(unchanged.notes.length, 1);
    assert.equal(unchanged.activeId, 'note-2');
});

test('setActiveNote, updateNoteContent, and hasAnyContent track state accurately', () => {
    let s = createInitialState('');
    assert.equal(hasAnyContent(s), false);

    s = addNote(s);
    s = updateNoteContent(s, 'note-2', '  important  ');
    assert.equal(hasAnyContent(s), true);

    s = setActiveNote(s, 'note-1');
    assert.equal(s.activeId, 'note-1');
    assert.equal(getActiveNote(s).content, '');
    assert.equal(hasAnyContent(s), true);
});
