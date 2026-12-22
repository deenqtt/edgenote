import Gio from 'gi://Gio';
import Meta from 'gi://Meta';
import Shell from 'gi://Shell';
import { Extension } from 'resource:///org/gnome/shell/extensions/extension.js';
import * as Main from 'resource:///org/gnome/shell/ui/main.js';

import { isDarkColorScheme } from './lib/layout.js';
import { NoteStorage } from './lib/storage.js';
import { EdgeNoteOverlay } from './ui/edgeNoteOverlay.js';

const KEYBINDING_NAME = 'toggle-shortcut';

export default class EdgeNoteExtension extends Extension {
    enable() {
        this._settings = this.getSettings();
        this._interfaceSettings = new Gio.Settings({ schema_id: 'org.gnome.desktop.interface' });
        this._storage = new NoteStorage();

        this._overlay = new EdgeNoteOverlay({
            settings: this._settings,
            storage: this._storage,
            isDark: this._detectDarkTheme(),
        });

        this._signalIds = [];

        this._connect(this._interfaceSettings, 'changed::color-scheme', () => {
            this._overlay?.setDarkTheme(this._detectDarkTheme());
        });
        this._connect(this._interfaceSettings, 'changed::gtk-theme', () => {
            this._overlay?.setDarkTheme(this._detectDarkTheme());
        });

        for (const key of ['dock-edge', 'dock-monitor', 'card-width', 'top-offset-percent', 'max-height-percent', 'font-size']) {
            this._connect(this._settings, `changed::${key}`, () => {
                this._overlay?.applySettings();
            });
        }

        this._connect(this._settings, 'changed::hide-in-fullscreen', () => {
            this._overlay?.remountChrome();
        });

        this._monitorsChangedId = Main.layoutManager.connect('monitors-changed', () => {
            this._overlay?.onMonitorsChanged();
        });

        Main.wm.addKeybinding(
            KEYBINDING_NAME,
            this._settings,
            Meta.KeyBindingFlags.IGNORE_AUTOREPEAT,
            Shell.ActionMode.NORMAL | Shell.ActionMode.OVERVIEW | Shell.ActionMode.POPUP,
            () => this._overlay?.toggle()
        );
    }

    disable() {
        try {
            Main.wm.removeKeybinding(KEYBINDING_NAME);
        } catch (err) {
            console.error('[EdgeNote] Failed to remove keybinding:', err);
        }

        if (this._monitorsChangedId) {
            Main.layoutManager.disconnect(this._monitorsChangedId);
            this._monitorsChangedId = 0;
        }

        if (this._signalIds) {
            for (const { obj, id } of this._signalIds)
                obj.disconnect(id);
            this._signalIds = [];
        }

        if (this._overlay) {
            this._overlay.destroy();
            this._overlay = null;
        }

        if (this._storage) {
            this._storage.destroy();
            this._storage = null;
        }

        this._interfaceSettings = null;
        this._settings = null;
    }

    _connect(obj, signal, callback) {
        const id = obj.connect(signal, callback);
        this._signalIds.push({ obj, id });
    }

    _detectDarkTheme() {
        const scheme = this._interfaceSettings.get_string('color-scheme');
        const gtkTheme = this._interfaceSettings.get_string('gtk-theme');
        return isDarkColorScheme(scheme, gtkTheme);
    }
}
