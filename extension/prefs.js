import Adw from 'gi://Adw';
import Gio from 'gi://Gio';
import Gtk from 'gi://Gtk';
import { ExtensionPreferences } from 'resource:///org/gnome/Shell/Extensions/js/extensions/prefs.js';

export default class EdgeNotePreferences extends ExtensionPreferences {
    fillPreferencesWindow(window) {
        const settings = this.getSettings();

        const page = new Adw.PreferencesPage({
            title: 'EdgeNote',
            icon_name: 'accessories-text-editor-symbolic',
        });
        window.add(page);

        // ---- Layout & Sizing ----
        const layoutGroup = new Adw.PreferencesGroup({
            title: 'Layout & Sizing',
            description: 'Sesuaikan posisi, lebar kartu, dan batas tinggi otomatis di tepi kanan layar.',
        });
        page.add(layoutGroup);

        const widthRow = new Adw.SpinRow({
            title: 'Lebar Kartu (px)',
            subtitle: 'Lebar kartu saat expanded (default 320 px)',
            adjustment: new Gtk.Adjustment({ lower: 240, upper: 560, step_increment: 10, page_increment: 40 }),
        });
        settings.bind('card-width', widthRow, 'value', Gio.SettingsBindFlags.DEFAULT);
        layoutGroup.add(widthRow);

        const topRow = new Adw.SpinRow({
            title: 'Posisi Vertikal (%)',
            subtitle: 'Jarak dari atas layar (default 10%)',
            adjustment: new Gtk.Adjustment({ lower: 4, upper: 75, step_increment: 2, page_increment: 10 }),
        });
        settings.bind('top-offset-percent', topRow, 'value', Gio.SettingsBindFlags.DEFAULT);
        layoutGroup.add(topRow);

        const maxHeightRow = new Adw.SpinRow({
            title: 'Maksimal Auto-Height (%)',
            subtitle: 'Batas tinggi sebelum scroll aktif (default 60%)',
            adjustment: new Gtk.Adjustment({ lower: 25, upper: 85, step_increment: 5, page_increment: 10 }),
        });
        settings.bind('max-height-percent', maxHeightRow, 'value', Gio.SettingsBindFlags.DEFAULT);
        layoutGroup.add(maxHeightRow);

        const fontRow = new Adw.SpinRow({
            title: 'Ukuran Font (px)',
            subtitle: 'Ukuran teks di dalam notepad (default 13 px)',
            adjustment: new Gtk.Adjustment({ lower: 10, upper: 22, step_increment: 1, page_increment: 2 }),
        });
        settings.bind('font-size', fontRow, 'value', Gio.SettingsBindFlags.DEFAULT);
        layoutGroup.add(fontRow);

        // ---- Behavior & Shortcut ----
        const behaviorGroup = new Adw.PreferencesGroup({
            title: 'Perilaku & Shortcut',
            description: 'Tema Dark/Light otomatis mengikuti pengaturan Appearance Ubuntu.',
        });
        page.add(behaviorGroup);

        const shortcutRow = new Adw.EntryRow({
            title: 'Toggle Shortcut (GTK Accelerator)',
            text: (settings.get_strv('toggle-shortcut')[0] || '<Super><Alt>n'),
            show_apply_button: true,
        });
        shortcutRow.connect('apply', () => {
            const val = shortcutRow.get_text().trim();
            settings.set_strv('toggle-shortcut', val ? [val] : []);
        });
        behaviorGroup.add(shortcutRow);

        const fullscreenRow = new Adw.SwitchRow({
            title: 'Sembunyikan saat Fullscreen',
            subtitle: 'Sembunyikan tab tepi kanan saat menonton video atau aplikasi fullscreen',
        });
        settings.bind('hide-in-fullscreen', fullscreenRow, 'active', Gio.SettingsBindFlags.DEFAULT);
        behaviorGroup.add(fullscreenRow);
    }
}
