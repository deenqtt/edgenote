//! Multi-note collection state matching `extension/lib/notes.js` schema v2.

use serde::{Deserialize, Deserializer, Serialize};
use std::collections::HashSet;

/// Maximum number of note tabs allowed in a single EdgeNote collection.
pub const MAX_NOTES: usize = 12;

fn deserialize_null_default<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    T: Default + Deserialize<'de>,
    D: Deserializer<'de>,
{
    Ok(Option::deserialize(deserializer)?.unwrap_or_default())
}

/// A single plain-text note entry stored inside `notes.json`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct NoteItem {
    #[serde(deserialize_with = "deserialize_null_default")]
    pub id: String,
    #[serde(deserialize_with = "deserialize_null_default")]
    pub content: String,
}

/// Persistent multi-note state serialized as `notes.json` (schema version 2).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct NotesState {
    pub version: u32,
    #[serde(deserialize_with = "deserialize_null_default")]
    pub active_id: String,
    #[serde(deserialize_with = "deserialize_null_default")]
    pub notes: Vec<NoteItem>,
}

impl Default for NotesState {
    fn default() -> Self {
        Self::initial("")
    }
}

impl NotesState {
    /// Creates an initial v2 state containing a single `note-1` with optional legacy text.
    pub fn initial(legacy_text: &str) -> Self {
        Self {
            version: 2,
            active_id: "note-1".to_string(),
            notes: vec![NoteItem {
                id: "note-1".to_string(),
                content: legacy_text.to_string(),
            }],
        }
    }

    /// Repairs empty collections, blank/duplicate IDs, oversized lists, and invalid `active_id`.
    pub fn normalize(self) -> Self {
        if self.notes.is_empty() {
            return Self::initial("");
        }

        let mut seen = HashSet::with_capacity(self.notes.len().min(MAX_NOTES));
        let mut notes = Vec::with_capacity(self.notes.len().min(MAX_NOTES));

        for (i, item) in self.notes.into_iter().enumerate() {
            if notes.len() >= MAX_NOTES {
                break;
            }
            let trimmed = item.id.trim();
            let mut id = if trimmed.is_empty() {
                format!("note-{}", i + 1)
            } else {
                trimmed.to_string()
            };
            while seen.contains(&id) {
                id = format!("{id}-{}", notes.len() + 1);
            }
            seen.insert(id.clone());
            notes.push(NoteItem {
                id,
                content: item.content,
            });
        }

        if notes.is_empty() {
            return Self::initial("");
        }

        let active_id = if seen.contains(&self.active_id) {
            self.active_id
        } else {
            notes[0].id.clone()
        };

        Self {
            version: 2,
            active_id,
            notes,
        }
    }

    /// Returns the currently active note, falling back to the first note if `active_id` is stale.
    pub fn active_note(&self) -> &NoteItem {
        self.notes
            .iter()
            .find(|n| n.id == self.active_id)
            .unwrap_or(&self.notes[0])
    }

    /// Appends a new empty note and activates it, returning `None` if `MAX_NOTES` is reached.
    pub fn add_note(&mut self) -> Option<&NoteItem> {
        if self.notes.len() >= MAX_NOTES {
            return None;
        }
        let id = next_note_id(&self.notes);
        self.active_id = id.clone();
        self.notes.push(NoteItem {
            id,
            content: String::new(),
        });
        self.notes.last()
    }

    /// Deletes the note matching `id`, selecting an adjacent fallback if it was active.
    /// Never deletes the last remaining note. Returns `true` if a note was removed.
    pub fn delete_note(&mut self, id: &str) -> bool {
        if self.notes.len() <= 1 {
            return false;
        }
        let Some(idx) = self.notes.iter().position(|n| n.id == id) else {
            return false;
        };
        self.notes.remove(idx);
        if self.active_id == id {
            let fallback_idx = idx.min(self.notes.len() - 1);
            self.active_id = self.notes[fallback_idx].id.clone();
        }
        true
    }

    /// Sets `active_id` to `id` if it exists and is not already active.
    pub fn set_active(&mut self, id: &str) -> bool {
        if self.active_id == id || !self.notes.iter().any(|n| n.id == id) {
            return false;
        }
        self.active_id = id.to_string();
        true
    }

    /// Updates the content of the note matching `id`. Returns `true` only if the value changed.
    pub fn update_content(&mut self, id: &str, content: impl Into<String>) -> bool {
        let value = content.into();
        let Some(note) = self.notes.iter_mut().find(|n| n.id == id) else {
            return false;
        };
        if note.content == value {
            return false;
        }
        note.content = value;
        true
    }

    /// Returns `true` if any note contains non-whitespace characters.
    pub fn has_any_content(&self) -> bool {
        self.notes.iter().any(|n| !n.content.trim().is_empty())
    }
}

fn next_note_id(notes: &[NoteItem]) -> String {
    let existing: HashSet<&str> = notes.iter().map(|n| n.id.as_str()).collect();
    let mut n = notes.len() + 1;
    loop {
        let candidate = format!("note-{n}");
        if !existing.contains(candidate.as_str()) {
            return candidate;
        }
        n += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initial_creates_single_note_with_legacy_text() {
        let state = NotesState::initial("hello");
        assert_eq!(state.version, 2);
        assert_eq!(state.active_id, "note-1");
        assert_eq!(state.notes.len(), 1);
        assert_eq!(state.active_note().id, "note-1");
        assert_eq!(state.active_note().content, "hello");
    }

    #[test]
    fn normalize_repairs_empty_notes_and_invalid_active_id() {
        let empty = NotesState {
            version: 1,
            active_id: "missing".to_string(),
            notes: vec![],
        }
        .normalize();
        assert_eq!(empty.version, 2);
        assert_eq!(empty.active_id, "note-1");
        assert_eq!(empty.notes.len(), 1);
        assert_eq!(empty.notes[0].content, "");

        let fixed = NotesState {
            version: 99,
            active_id: "missing".to_string(),
            notes: vec![
                NoteItem {
                    id: " a ".to_string(),
                    content: "one".to_string(),
                },
                NoteItem {
                    id: "a".to_string(),
                    content: "dup".to_string(),
                },
                NoteItem {
                    id: "   ".to_string(),
                    content: "blank".to_string(),
                },
            ],
        }
        .normalize();
        assert_eq!(fixed.version, 2);
        assert_eq!(fixed.notes.len(), 3);
        assert_eq!(fixed.notes[0].id, "a");
        assert_eq!(fixed.notes[1].id, "a-2");
        assert_eq!(fixed.notes[2].id, "note-3");
        assert_eq!(fixed.active_id, "a");
    }

    #[test]
    fn normalize_caps_notes_to_max_notes_and_preserves_valid_active_id() {
        let notes: Vec<NoteItem> = (1..=15)
            .map(|i| NoteItem {
                id: format!("n-{i}"),
                content: format!("c-{i}"),
            })
            .collect();
        let state = NotesState {
            version: 2,
            active_id: "n-5".to_string(),
            notes,
        }
        .normalize();

        assert_eq!(state.notes.len(), MAX_NOTES);
        assert_eq!(state.active_id, "n-5");

        let dropped_active = NotesState {
            version: 2,
            active_id: "n-15".to_string(),
            notes: (1..=15)
                .map(|i| NoteItem {
                    id: format!("n-{i}"),
                    content: String::new(),
                })
                .collect(),
        }
        .normalize();
        assert_eq!(dropped_active.notes.len(), MAX_NOTES);
        assert_eq!(dropped_active.active_id, "n-1");
    }

    #[test]
    fn add_note_appends_active_note_up_to_max_notes() {
        let mut state = NotesState::initial("first");
        let added = state.add_note().expect("2nd note should be added");
        assert_eq!(added.id, "note-2");
        assert_eq!(added.content, "");
        assert_eq!(state.notes.len(), 2);
        assert_eq!(state.active_id, "note-2");

        for _ in 2..MAX_NOTES {
            assert!(state.add_note().is_some());
        }
        assert_eq!(state.notes.len(), MAX_NOTES);
        assert!(state.add_note().is_none());
        assert_eq!(state.notes.len(), MAX_NOTES);
    }

    #[test]
    fn add_note_skips_existing_ids_after_deletion() {
        let mut state = NotesState::initial("1");
        state.add_note();
        state.add_note();
        assert!(state.delete_note("note-2"));
        // notes.len() is 2, so next candidate starts at note-3 which already exists -> note-4
        let added = state.add_note().expect("should find unique note-4");
        assert_eq!(added.id, "note-4");
    }

    #[test]
    fn delete_note_selects_adjacent_fallback_and_keeps_last_note() {
        let mut state = NotesState::initial("n1");
        state.add_note();
        state.update_content("note-2", "n2");
        state.add_note();
        state.update_content("note-3", "n3");

        // Deleting missing ID returns false
        assert!(!state.delete_note("missing"));

        // Delete active last tab -> falls back to previous tab (note-2)
        assert!(state.delete_note("note-3"));
        assert_eq!(state.notes.len(), 2);
        assert_eq!(state.active_id, "note-2");

        // Delete first tab while second is active -> keeps second active
        assert!(state.delete_note("note-1"));
        assert_eq!(state.notes.len(), 1);
        assert_eq!(state.active_id, "note-2");

        // Deleting the last remaining tab is a no-op
        assert!(!state.delete_note("note-2"));
        assert_eq!(state.notes.len(), 1);
        assert_eq!(state.active_id, "note-2");
    }

    #[test]
    fn delete_middle_active_note_falls_back_to_next_tab_at_same_index() {
        let mut state = NotesState::initial("1");
        state.add_note();
        state.add_note();
        assert!(state.set_active("note-2"));
        assert!(state.delete_note("note-2"));
        assert_eq!(state.active_id, "note-3");
    }

    #[test]
    fn set_active_update_content_and_has_any_content() {
        let mut state = NotesState::initial("");
        assert!(!state.has_any_content());

        assert!(!state.set_active("note-1")); // already active
        assert!(!state.set_active("missing")); // unknown id

        state.add_note();
        assert!(!state.update_content("missing", "x"));
        assert!(!state.update_content("note-2", "")); // unchanged
        assert!(state.update_content("note-2", "  important  "));
        assert!(!state.update_content("note-2", "  important  ")); // unchanged
        assert!(state.has_any_content());

        assert!(state.set_active("note-1"));
        assert_eq!(state.active_id, "note-1");
        assert_eq!(state.active_note().content, "");
        assert!(state.has_any_content());

        // Whitespace-only content counts as empty for has_any_content
        assert!(state.update_content("note-2", "   \n\t "));
        assert!(!state.has_any_content());
    }

    #[test]
    fn json_serialization_matches_extension_v2_schema() {
        let state = NotesState::initial("hi");
        let json = serde_json::to_string(&state).expect("serialize");
        assert_eq!(
            json,
            r#"{"version":2,"activeId":"note-1","notes":[{"id":"note-1","content":"hi"}]}"#
        );

        let decoded: NotesState = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(decoded, state);

        // Null / missing fields deserialize cleanly and normalize safely
        let partial: NotesState =
            serde_json::from_str(r#"{"notes":[{"id":null,"content":null}]}"#).expect("partial");
        let normalized = partial.normalize();
        assert_eq!(normalized, NotesState::initial(""));
    }
}
