import test from 'node:test';
import assert from 'node:assert/strict';
import { UndoStack } from '../extension/lib/history.js';

test('UndoStack starts with initial snapshot and cannot undo/redo', () => {
    const stack = new UndoStack('hello');
    assert.equal(stack.current(), 'hello');
    assert.equal(stack.canUndo(), false);
    assert.equal(stack.canRedo(), false);
    assert.equal(stack.undo(), null);
    assert.equal(stack.redo(), null);
});

test('UndoStack pushes distinct snapshots and supports undo & redo', () => {
    const stack = new UndoStack('');
    stack.push('a');
    stack.push('ab');
    stack.push('abc');

    assert.equal(stack.current(), 'abc');
    assert.equal(stack.canUndo(), true);
    assert.equal(stack.undo(), 'ab');
    assert.equal(stack.undo(), 'a');
    assert.equal(stack.undo(), '');
    assert.equal(stack.canUndo(), false);

    assert.equal(stack.canRedo(), true);
    assert.equal(stack.redo(), 'a');
    assert.equal(stack.redo(), 'ab');
    assert.equal(stack.redo(), 'abc');
    assert.equal(stack.canRedo(), false);
});

test('UndoStack ignores duplicate consecutive snapshots', () => {
    const stack = new UndoStack('same');
    stack.push('same');
    assert.equal(stack.canUndo(), false);
});

test('UndoStack clears redo branch when pushing after undo', () => {
    const stack = new UndoStack('v1');
    stack.push('v2');
    stack.push('v3');
    assert.equal(stack.undo(), 'v2');
    stack.push('v2-branch');
    assert.equal(stack.canRedo(), false);
    assert.equal(stack.undo(), 'v2');
});

test('UndoStack enforces maxEntries cap', () => {
    const stack = new UndoStack('0', 3);
    stack.push('1');
    stack.push('2');
    stack.push('3');
    stack.push('4');

    assert.equal(stack.current(), '4');
    assert.equal(stack.undo(), '3');
    assert.equal(stack.undo(), '2');
    assert.equal(stack.undo(), null);
});
