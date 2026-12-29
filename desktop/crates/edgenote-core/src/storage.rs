//! Crash-safe atomic JSON persistence and legacy `note.txt` migration.

use crate::notes::NotesState;
use crate::settings::AppSettings;
use directories::ProjectDirs;
use serde::Serialize;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};
use uuid::Uuid;

#[cfg(unix)]
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};

const NOTES_FILE: &str = "notes.json";
const SETTINGS_FILE: &str = "settings.json";
const LEGACY_NOTE_FILE: &str = "note.txt";

/// Errors returned by [`FileStore`] operations.
#[derive(Debug, thiserror::Error)]
pub enum StorageError {
    #[error("unable to determine application data directory")]
    NoDataDir,
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("JSON serialization error: {0}")]
    Json(#[from] serde_json::Error),
}

/// Local file-backed persistence for notes and application settings.
#[derive(Debug, Clone)]
pub struct FileStore {
    data_dir: PathBuf,
}

impl FileStore {
    /// Opens or creates the store at the OS-standard EdgeNote data directory.
    pub fn default_location() -> Result<Self, StorageError> {
        let dirs = ProjectDirs::from("io.github.deenqtt", "EdgeNote", "edgenote")
            .ok_or(StorageError::NoDataDir)?;
        Self::new(dirs.data_dir())
    }

    /// Opens or creates the store inside `dir`, enforcing private directory permissions on Unix.
    pub fn new(dir: impl Into<PathBuf>) -> Result<Self, StorageError> {
        let data_dir = dir.into();
        ensure_private_dir(&data_dir)?;
        Ok(Self { data_dir })
    }

    /// Returns the base data directory path.
    pub fn data_dir(&self) -> &Path {
        &self.data_dir
    }

    /// Returns the full path to `notes.json`.
    pub fn notes_path(&self) -> PathBuf {
        self.data_dir.join(NOTES_FILE)
    }

    /// Returns the full path to `settings.json`.
    pub fn settings_path(&self) -> PathBuf {
        self.data_dir.join(SETTINGS_FILE)
    }

    /// Loads `notes.json`, preserving corrupt files and migrating legacy `note.txt` if needed.
    pub fn load_notes(&self) -> NotesState {
        let notes_path = self.notes_path();
        match fs::read(&notes_path) {
            Ok(bytes) => match std::str::from_utf8(&bytes) {
                Ok(raw) => match serde_json::from_str::<NotesState>(raw) {
                    Ok(parsed) => return parsed.normalize(),
                    Err(_) => {
                        self.backup_corrupt_file(&notes_path, NOTES_FILE);
                        return NotesState::initial("");
                    }
                },
                Err(_) => {
                    self.backup_corrupt_file(&notes_path, NOTES_FILE);
                    return NotesState::initial("");
                }
            },
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
            Err(_) => {
                // Non-corruption I/O error (e.g., permission denied, sharing violation):
                // leave notes.json untouched on disk.
                return NotesState::initial("");
            }
        }

        let legacy_path = self.data_dir.join(LEGACY_NOTE_FILE);
        if let Ok(legacy_text) = fs::read_to_string(&legacy_path) {
            let migrated = NotesState::initial(&legacy_text);
            let _ = self.save_notes(&migrated);
            return migrated;
        }

        NotesState::initial("")
    }

    /// Atomically normalizes and writes `notes.json`.
    pub fn save_notes(&self, state: &NotesState) -> Result<(), StorageError> {
        ensure_private_dir(&self.data_dir)?;
        let normalized = state.clone().normalize();
        write_atomic_json(&self.notes_path(), &normalized)
    }

    /// Loads `settings.json`, clamping values and falling back to defaults if missing or corrupt.
    pub fn load_settings(&self) -> AppSettings {
        let settings_path = self.settings_path();
        match fs::read_to_string(&settings_path) {
            Ok(raw) => match serde_json::from_str::<AppSettings>(&raw) {
                Ok(parsed) => parsed.clamped(),
                Err(_) => AppSettings::default(),
            },
            Err(_) => AppSettings::default(),
        }
    }

    /// Atomically clamps and writes `settings.json`.
    pub fn save_settings(&self, settings: &AppSettings) -> Result<(), StorageError> {
        ensure_private_dir(&self.data_dir)?;
        let clamped = settings.clone().clamped();
        write_atomic_json(&self.settings_path(), &clamped)
    }

    fn backup_corrupt_file(&self, path: &Path, base_name: &str) {
        let epoch_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis();
        let primary = self
            .data_dir
            .join(format!("{base_name}.corrupt.{epoch_ms}"));
        let backup = if !primary.exists() {
            primary
        } else {
            let mut suffix = 1usize;
            loop {
                let candidate = self
                    .data_dir
                    .join(format!("{base_name}.corrupt.{epoch_ms}.{suffix}"));
                if !candidate.exists() {
                    break candidate;
                }
                suffix += 1;
            }
        };
        let _ = fs::rename(path, backup);
    }
}

/// Ensures `dir` exists and restricts its Unix permissions to `0700`.
pub fn ensure_private_dir(dir: &Path) -> Result<(), StorageError> {
    fs::create_dir_all(dir)?;
    #[cfg(unix)]
    fs::set_permissions(dir, fs::Permissions::from_mode(0o700))?;
    Ok(())
}

/// Resolves the parent directory of `target`, normalizing missing or empty parents to `"."`.
fn resolve_parent_dir(target: &Path) -> &Path {
    match target.parent() {
        Some(p) if !p.as_os_str().is_empty() => p,
        _ => Path::new("."),
    }
}

/// Serializes `value` as pretty JSON and writes it atomically via a sibling temp file,
/// `sync_all()`, and `rename()` (with `0600` permissions on Unix).
pub fn write_atomic_json<T: Serialize>(target: &Path, value: &T) -> Result<(), StorageError> {
    let dir = resolve_parent_dir(target);
    if !dir.exists() {
        fs::create_dir_all(dir)?;
    }

    let bytes = serde_json::to_vec_pretty(value)?;
    let file_name = target
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("data");
    let tmp_path = dir.join(format!(".{file_name}.tmp.{}", Uuid::new_v4()));

    let mut opts = OpenOptions::new();
    opts.write(true).create_new(true);
    #[cfg(unix)]
    opts.mode(0o600);

    let mut file = opts.open(&tmp_path)?;

    let result = (|| -> Result<(), StorageError> {
        #[cfg(unix)]
        file.set_permissions(fs::Permissions::from_mode(0o600))?;
        file.write_all(&bytes)?;
        file.sync_all()?;
        drop(file);
        fs::rename(&tmp_path, target)?;
        Ok(())
    })();

    if result.is_err() {
        let _ = fs::remove_file(&tmp_path);
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::DockEdge;
    use crate::settings::ThemePreference;

    struct TestDir(PathBuf);

    impl TestDir {
        fn new() -> Self {
            let path = std::env::temp_dir().join(format!("edgenote-core-test-{}", Uuid::new_v4()));
            fs::create_dir_all(&path).expect("create test temp dir");
            Self(path)
        }

        fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for TestDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn notes_roundtrip_normalizes_and_leaves_no_temp_files() {
        let dir = TestDir::new();
        let store = FileStore::new(dir.path().join("nested/data")).expect("create store");

        let mut state = NotesState::initial("first note");
        state.add_note();
        state.update_content("note-2", "second note");
        store.save_notes(&state).expect("save notes");

        let loaded = store.load_notes();
        assert_eq!(loaded, state);

        let entries: Vec<String> = fs::read_dir(store.data_dir())
            .expect("read dir")
            .filter_map(|e| e.ok())
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(entries, vec!["notes.json"]);
    }

    #[cfg(unix)]
    #[test]
    fn unix_permissions_enforce_0700_dir_and_0600_files() {
        let dir = TestDir::new();
        let store = FileStore::new(dir.path().join("private")).expect("create store");

        let dir_mode = fs::metadata(store.data_dir())
            .expect("dir metadata")
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(dir_mode, 0o700);

        store
            .save_notes(&NotesState::initial("secret"))
            .expect("save notes");
        let notes_mode = fs::metadata(store.notes_path())
            .expect("notes metadata")
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(notes_mode, 0o600);

        store
            .save_settings(&AppSettings::default())
            .expect("save settings");
        let settings_mode = fs::metadata(store.settings_path())
            .expect("settings metadata")
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(settings_mode, 0o600);
    }

    #[test]
    fn load_notes_migrates_legacy_note_txt_when_notes_json_missing() {
        let dir = TestDir::new();
        let store = FileStore::new(dir.path()).expect("create store");
        fs::write(store.data_dir().join("note.txt"), "legacy reminder\nline 2")
            .expect("write legacy note.txt");

        let loaded = store.load_notes();
        assert_eq!(loaded.version, 2);
        assert_eq!(loaded.active_id, "note-1");
        assert_eq!(loaded.notes.len(), 1);
        assert_eq!(loaded.active_note().content, "legacy reminder\nline 2");
        assert!(store.notes_path().exists());

        // Subsequent loads read notes.json instead of overwriting from note.txt
        let mut updated = loaded.clone();
        updated.update_content("note-1", "edited v2");
        store.save_notes(&updated).expect("save edited");
        assert_eq!(store.load_notes().active_note().content, "edited v2");
    }

    #[test]
    fn load_notes_preserves_corrupt_json_backup_and_returns_fresh_state() {
        let dir = TestDir::new();
        let store = FileStore::new(dir.path()).expect("create store");
        let corrupt_payload = "{ not valid json — keep my text safe!";
        fs::write(store.notes_path(), corrupt_payload).expect("write corrupt notes.json");

        let recovered = store.load_notes();
        assert_eq!(recovered, NotesState::initial(""));
        assert!(!store.notes_path().exists());

        let backups: Vec<PathBuf> = fs::read_dir(store.data_dir())
            .expect("read dir")
            .filter_map(|e| e.ok())
            .map(|e| e.path())
            .filter(|p| {
                p.file_name()
                    .and_then(|n| n.to_str())
                    .is_some_and(|n| n.starts_with("notes.json.corrupt."))
            })
            .collect();
        assert_eq!(backups.len(), 1);
        assert_eq!(
            fs::read_to_string(&backups[0]).expect("read backup"),
            corrupt_payload
        );
    }

    #[test]
    fn load_notes_preserves_non_utf8_notes_file_as_corrupt_backup() {
        let dir = TestDir::new();
        let store = FileStore::new(dir.path()).expect("create store");
        let bad_bytes = [0xff_u8, 0xfe, 0x00, 0x80];
        fs::write(store.notes_path(), bad_bytes).expect("write binary garbage");

        let recovered = store.load_notes();
        assert_eq!(recovered, NotesState::initial(""));

        let backups: Vec<PathBuf> = fs::read_dir(store.data_dir())
            .expect("read dir")
            .filter_map(|e| e.ok())
            .map(|e| e.path())
            .filter(|p| {
                p.file_name()
                    .and_then(|n| n.to_str())
                    .is_some_and(|n| n.starts_with("notes.json.corrupt."))
            })
            .collect();
        assert_eq!(backups.len(), 1);
        assert_eq!(fs::read(&backups[0]).expect("read backup"), bad_bytes);
    }

    #[test]
    fn settings_roundtrip_clamps_and_handles_missing_or_corrupt_files() {
        let dir = TestDir::new();
        let store = FileStore::new(dir.path()).expect("create store");

        // Missing file returns defaults
        assert_eq!(store.load_settings(), AppSettings::default());

        // Saving out-of-range settings clamps before writing
        let unclamped = AppSettings {
            edge: DockEdge::Left,
            top_offset_percent: 200,
            card_width: 50,
            max_height_percent: 10,
            font_size: 40,
            theme: ThemePreference::Dark,
            autostart: true,
            pinned: true,
            global_shortcut: "Ctrl+Alt+K".to_string(),
        };
        store.save_settings(&unclamped).expect("save settings");
        let loaded = store.load_settings();
        assert_eq!(loaded, unclamped.clamped());

        // Corrupt settings.json falls back to defaults without panicking
        fs::write(store.settings_path(), "broken json").expect("write corrupt settings");
        assert_eq!(store.load_settings(), AppSettings::default());
    }

    #[test]
    fn write_atomic_json_cleans_up_temp_file_on_rename_failure() {
        let dir = TestDir::new();
        // Target path is an existing directory, so fs::rename(file, dir) fails
        let target_dir = dir.path().join("target_is_dir");
        fs::create_dir_all(&target_dir).expect("create dir at target");

        let res = write_atomic_json(&target_dir, &NotesState::initial("x"));
        assert!(res.is_err());

        let leftovers: Vec<String> = fs::read_dir(dir.path())
            .expect("read dir")
            .filter_map(|e| e.ok())
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .filter(|name| name.contains(".tmp."))
            .collect();
        assert!(leftovers.is_empty(), "leftover temp files: {leftovers:?}");
    }

    #[test]
    fn new_fails_when_data_dir_is_an_existing_file() {
        let dir = TestDir::new();
        let file_path = dir.path().join("not_a_dir");
        fs::write(&file_path, "file").expect("write file");

        let res = FileStore::new(&file_path);
        assert!(matches!(res, Err(StorageError::Io(_))));
    }

    #[test]
    fn default_location_resolves_project_dirs() {
        let dirs = ProjectDirs::from("io.github.deenqtt", "EdgeNote", "edgenote");
        assert!(dirs.is_some());
    }

    #[test]
    fn load_notes_does_not_quarantine_on_non_corruption_io_error() {
        let dir = TestDir::new();
        let store = FileStore::new(dir.path()).expect("create store");
        // Put a directory at notes.json so fs::read fails with IsADirectory / PermissionDenied
        fs::create_dir_all(store.notes_path()).expect("create dir at notes.json");

        let recovered = store.load_notes();
        assert_eq!(recovered, NotesState::initial(""));
        assert!(store.notes_path().is_dir());

        let backups: Vec<PathBuf> = fs::read_dir(store.data_dir())
            .expect("read dir")
            .filter_map(|e| e.ok())
            .map(|e| e.path())
            .filter(|p| {
                p.file_name()
                    .and_then(|n| n.to_str())
                    .is_some_and(|n| n.starts_with("notes.json.corrupt."))
            })
            .collect();
        assert!(
            backups.is_empty(),
            "unexpected corrupt backups: {backups:?}"
        );
    }

    #[cfg(unix)]
    #[test]
    fn load_notes_does_not_quarantine_on_permission_denied() {
        let dir = TestDir::new();
        let store = FileStore::new(dir.path()).expect("create store");
        let original =
            r#"{"version":2,"activeId":"note-1","notes":[{"id":"note-1","content":"keep"}]}"#;
        fs::write(store.notes_path(), original).expect("write notes.json");
        fs::set_permissions(store.notes_path(), fs::Permissions::from_mode(0o000))
            .expect("chmod 000");

        // Only run assertion when running as non-root (where mode 000 denies reads)
        let denied = fs::read(store.notes_path()).is_err();
        if denied {
            let recovered = store.load_notes();
            assert_eq!(recovered, NotesState::initial(""));
            assert!(store.notes_path().exists());

            let backups: Vec<PathBuf> = fs::read_dir(store.data_dir())
                .expect("read dir")
                .filter_map(|e| e.ok())
                .map(|e| e.path())
                .filter(|p| {
                    p.file_name()
                        .and_then(|n| n.to_str())
                        .is_some_and(|n| n.starts_with("notes.json.corrupt."))
                })
                .collect();
            assert!(
                backups.is_empty(),
                "unexpected corrupt backups: {backups:?}"
            );
        }

        // Restore permissions so TestDir Drop cleanup succeeds cleanly
        let _ = fs::set_permissions(store.notes_path(), fs::Permissions::from_mode(0o600));
    }

    #[test]
    fn write_atomic_json_normalizes_bare_filename_parent_and_preserves_existing_parent_perms() {
        assert_eq!(resolve_parent_dir(Path::new("notes.json")), Path::new("."));
        assert_eq!(resolve_parent_dir(Path::new("")), Path::new("."));
        assert_eq!(
            resolve_parent_dir(Path::new("/tmp/edgenote/notes.json")),
            Path::new("/tmp/edgenote")
        );

        let dir = TestDir::new();
        let shared = dir.path().join("shared");
        fs::create_dir_all(&shared).expect("create shared dir");
        #[cfg(unix)]
        fs::set_permissions(&shared, fs::Permissions::from_mode(0o755)).expect("chmod 755");

        let target = shared.join("sample.json");
        write_atomic_json(&target, &NotesState::initial("ok")).expect("write sample.json");
        assert!(target.exists());

        #[cfg(unix)]
        {
            let dir_mode = fs::metadata(&shared)
                .expect("shared metadata")
                .permissions()
                .mode()
                & 0o777;
            assert_eq!(dir_mode, 0o755);

            let file_mode = fs::metadata(&target)
                .expect("file metadata")
                .permissions()
                .mode()
                & 0o777;
            assert_eq!(file_mode, 0o600);
        }

        // Also creates missing nested parents when parent does not yet exist
        let nested_target = dir.path().join("new_parent/sub/sample.json");
        write_atomic_json(&nested_target, &NotesState::initial("nested"))
            .expect("write nested sample.json");
        assert!(nested_target.exists());
    }
}
