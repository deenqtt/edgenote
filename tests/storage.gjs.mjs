import GLib from 'gi://GLib';
import Gio from 'gi://Gio';
import { NoteStorage } from '../extension/lib/storage.js';

function assertEq(actual, expected, label) {
    if (actual !== expected)
        throw new Error(`FAIL [${label}]: expected ${JSON.stringify(expected)}, got ${JSON.stringify(actual)}`);
}

const tmpDir = GLib.dir_make_tmp('edgenote-test-XXXXXX');
const notesPath = GLib.build_filenamev([tmpDir, 'nested', 'notes.json']);
const legacyPath = GLib.build_filenamev([tmpDir, 'nested', 'note.txt']);

try {
    const storage = new NoteStorage({ filePath: notesPath, legacyFilePath: legacyPath, debounceMs: 50 });

    // 1. Missing files return empty initial state with 1 note
    const emptyState = storage.loadState();
    assertEq(emptyState.notes.length, 1, 'initial notes count');
    assertEq(emptyState.notes[0].content, '', 'initial note content');

    // 2. Legacy note.txt automatically migrates when notes.json does not exist
    GLib.mkdir_with_parents(GLib.path_get_dirname(legacyPath), 0o700);
    GLib.file_set_contents(legacyPath, new TextEncoder().encode('Legacy Line 1\nLegacy Line 2'));
    const migrated = storage.loadState();
    assertEq(migrated.notes.length, 1, 'migrated notes count');
    assertEq(migrated.notes[0].content, 'Legacy Line 1\nLegacy Line 2', 'migrated content matches legacy note.txt');

    // 3. Immediate save writes multi-note JSON atomically
    storage.saveStateNow({
        version: 2,
        activeId: 'note-2',
        notes: [
            { id: 'note-1', content: 'First' },
            { id: 'note-2', content: 'Second' },
        ],
    });
    const reloaded = storage.loadState();
    assertEq(reloaded.notes.length, 2, 'reloaded notes count');
    assertEq(reloaded.activeId, 'note-2', 'reloaded activeId');
    assertEq(reloaded.notes[1].content, 'Second', 'reloaded second note');

    // 4. Debounced save + flush writes latest pending state immediately
    let savedEvents = 0;
    storage.scheduleSaveState({
        activeId: 'note-1',
        notes: [{ id: 'note-1', content: 'Draft A' }],
    }, () => { savedEvents++; });
    storage.scheduleSaveState({
        activeId: 'note-1',
        notes: [{ id: 'note-1', content: 'Final Draft' }],
    }, () => { savedEvents++; });
    storage.flush();
    const afterFlush = storage.loadState();
    assertEq(afterFlush.notes[0].content, 'Final Draft', 'load after flush');
    assertEq(savedEvents, 1, 'onSaved callback invoked once on flush');

    // 5. Destroy cleans up cleanly without throwing
    storage.destroy();
    print('PASS: storage.gjs.mjs (9 assertions)');
} finally {
    const rmRecursive = dirPath => {
        const dir = Gio.File.new_for_path(dirPath);
        const iter = dir.enumerate_children('standard::name,standard::type', Gio.FileQueryInfoFlags.NONE, null);
        let info;
        while ((info = iter.next_file(null)) !== null) {
            const child = GLib.build_filenamev([dirPath, info.get_name()]);
            if (info.get_file_type() === Gio.FileType.DIRECTORY)
                rmRecursive(child);
            else
                Gio.File.new_for_path(child).delete(null);
        }
        dir.delete(null);
    };
    rmRecursive(tmpDir);
}
