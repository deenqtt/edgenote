//! EdgeNote Desktop presentation views and shared keyboard shortcut mapping.

pub mod card;
pub mod pill;
pub mod settings;

use crate::state::{EdgeNoteApp, Message, ViewMode};
use iced::keyboard::{key, Key, Modifiers};
use iced::Element;

/// Top-level `iced` view dispatcher switching cleanly between the collapsed pill and expanded card.
pub fn view(app: &EdgeNoteApp) -> Element<'_, Message> {
    match app.view_mode() {
        ViewMode::Collapsed | ViewMode::Dragging => pill::view(app),
        ViewMode::Expanded | ViewMode::Settings => card::view(app),
    }
}

/// Maps platform-native keyboard shortcuts to EdgeNote [`Message`]s.
///
/// When `in_editor` is `true`, unmodified `Tab` inserts two spaces. Command shortcuts use
/// `modifiers.command()` (`Ctrl` on Windows/Linux, `Cmd` on macOS), and `Ctrl+Y` triggers Redo.
pub fn map_shortcut(
    key: &Key,
    physical_key: key::Physical,
    modifiers: Modifiers,
    in_editor: bool,
) -> Option<Message> {
    if *key == Key::Named(key::Named::Escape) {
        return Some(Message::EscapePressed);
    }

    if in_editor && *key == Key::Named(key::Named::Tab) && modifiers.is_empty() {
        return Some(Message::InsertIndent);
    }

    if modifiers.alt() {
        return None;
    }

    let latin = key.to_latin(physical_key)?.to_ascii_lowercase();

    if modifiers.control() && !modifiers.shift() && latin == 'y' {
        return Some(Message::Redo);
    }

    if modifiers.command() {
        return match latin {
            't' | 'n' if !modifiers.shift() => Some(Message::AddTab),
            'w' if !modifiers.shift() => Some(Message::DeleteActiveTab),
            'z' if modifiers.shift() => Some(Message::Redo),
            'z' => Some(Message::Undo),
            '1'..='9' if !modifiers.shift() => {
                let idx = (latin as usize) - ('1' as usize);
                Some(Message::SelectTabIndex(idx))
            }
            _ => None,
        };
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn map_shortcut_covers_all_required_shortcuts() {
        assert!(matches!(
            map_shortcut(
                &Key::Named(key::Named::Escape),
                key::Physical::Code(key::Code::Escape),
                Modifiers::empty(),
                false,
            ),
            Some(Message::EscapePressed)
        ));

        // Tab only inserts indent inside the editor without modifiers
        assert!(matches!(
            map_shortcut(
                &Key::Named(key::Named::Tab),
                key::Physical::Code(key::Code::Tab),
                Modifiers::empty(),
                true,
            ),
            Some(Message::InsertIndent)
        ));
        assert!(map_shortcut(
            &Key::Named(key::Named::Tab),
            key::Physical::Code(key::Code::Tab),
            Modifiers::empty(),
            false,
        )
        .is_none());
        assert!(map_shortcut(
            &Key::Named(key::Named::Tab),
            key::Physical::Code(key::Code::Tab),
            Modifiers::SHIFT,
            true,
        )
        .is_none());

        // Cmd/Ctrl+T, Cmd/Ctrl+N, Cmd/Ctrl+W
        assert!(matches!(
            map_shortcut(
                &Key::Character("t".into()),
                key::Physical::Code(key::Code::KeyT),
                Modifiers::COMMAND,
                true,
            ),
            Some(Message::AddTab)
        ));
        assert!(matches!(
            map_shortcut(
                &Key::Character("n".into()),
                key::Physical::Code(key::Code::KeyN),
                Modifiers::COMMAND,
                false,
            ),
            Some(Message::AddTab)
        ));
        assert!(matches!(
            map_shortcut(
                &Key::Character("w".into()),
                key::Physical::Code(key::Code::KeyW),
                Modifiers::COMMAND,
                false,
            ),
            Some(Message::DeleteActiveTab)
        ));

        // Undo & Redo (Cmd/Ctrl+Z, Cmd/Ctrl+Shift+Z, Ctrl+Y)
        assert!(matches!(
            map_shortcut(
                &Key::Character("z".into()),
                key::Physical::Code(key::Code::KeyZ),
                Modifiers::COMMAND,
                true,
            ),
            Some(Message::Undo)
        ));
        assert!(matches!(
            map_shortcut(
                &Key::Character("Z".into()),
                key::Physical::Code(key::Code::KeyZ),
                Modifiers::COMMAND | Modifiers::SHIFT,
                true,
            ),
            Some(Message::Redo)
        ));
        assert!(matches!(
            map_shortcut(
                &Key::Character("y".into()),
                key::Physical::Code(key::Code::KeyY),
                Modifiers::CTRL,
                true,
            ),
            Some(Message::Redo)
        ));

        // Cmd/Ctrl+1..=9
        for digit in 1..=9u8 {
            let s = digit.to_string();
            let code = match digit {
                1 => key::Code::Digit1,
                2 => key::Code::Digit2,
                3 => key::Code::Digit3,
                4 => key::Code::Digit4,
                5 => key::Code::Digit5,
                6 => key::Code::Digit6,
                7 => key::Code::Digit7,
                8 => key::Code::Digit8,
                _ => key::Code::Digit9,
            };
            assert!(matches!(
                map_shortcut(
                    &Key::Character(s.into()),
                    key::Physical::Code(code),
                    Modifiers::COMMAND,
                    true,
                ),
                Some(Message::SelectTabIndex(idx)) if idx == (digit as usize - 1)
            ));
        }

        // Alt-modified shortcuts are ignored so global hotkeys / AltGr do not collide
        assert!(map_shortcut(
            &Key::Character("n".into()),
            key::Physical::Code(key::Code::KeyN),
            Modifiers::COMMAND | Modifiers::ALT,
            true,
        )
        .is_none());
    }
}
