import GLib from 'gi://GLib';
import Gio from 'gi://Gio';
import { NoteStorage } from '../extension/lib/storage.js';

function assertEq(actual, expected, label) {
    if (actual !== expected)
        throw new Error(`FAIL [${label}]: expected ${JSON.stringify(expected)}, got ${JSON.stringify(actual)}`);
}

const tmpDir = GLib.dir_make_tmp('edgenote-test-XXXXXX');
const notePath = GLib.build_filenamev([tmpDir, 'nested', 'note.txt']);

try {
    const storage = new NoteStorage({ filePath: notePath, debounceMs: 50 });

    // 1. Missing file returns empty string
    assertEq(storage.load(), '', 'load missing file');

    // 2. Immediate save writes atomically and creates parent dirs
    storage.saveNow('Line 1\nLine 2');
    assertEq(storage.load(), 'Line 1\nLine 2', 'load after saveNow');

    // 3. Debounced save + flush writes latest pending content immediately
    let savedEvents = 0;
    storage.scheduleSave('Draft A', () => { savedEvents++; });
    storage.scheduleSave('Final Draft', () => { savedEvents++; });
    storage.flush();
    assertEq(storage.load(), 'Final Draft', 'load after flush');
    assertEq(savedEvents, 1, 'onSaved callback invoked once on flush');

    // 4. Destroy cleans up cleanly without throwing
    storage.destroy();
    print('PASS: storage.gjs.mjs (4 assertions)');
} finally {
    // Cleanup temp directory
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
