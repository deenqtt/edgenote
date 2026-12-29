//! Expanded floating card + protruding vertical side tab rail matching `extension/stylesheet.css`.

use crate::state::{EdgeNoteApp, Message, SaveIndicator, ViewMode};
use crate::theme::{
    card_container_style, dot_container_style, editor_style, header_container_style,
    header_divider_style, icon_button_style, scrollable_style, tab_add_button_style,
    tab_button_style, tab_close_button_style, tab_container_style, tab_select_button_style,
    Palette, HEADER_ACTION_SPACING, HEADER_HEIGHT, ICON_BUTTON_SIZE, SAVE_DOT_SIZE,
    SCROLLBAR_WIDTH, TAB_ADD_HEIGHT, TAB_CLOSE_SIZE, TAB_LABEL_FONT_SIZE, TAB_RAIL_SPACING,
    TAB_RAIL_TOP_PADDING, TITLE_FONT_SIZE,
};
use crate::ui::{map_shortcut, settings};
use edgenote_core::layout::{DockEdge, TAB_RAIL_WIDTH};
use iced::alignment::{Horizontal, Vertical};
use iced::widget::{
    button, column, container, mouse_area, row, scrollable, space, text, text_editor, tooltip,
    Space,
};
use iced::{Alignment, Element, Font, Length, Padding};

/// Stable widget ID for the multiline `text_editor` so focus operations target it directly.
pub fn editor_widget_id() -> iced::widget::Id {
    iced::widget::Id::new("edgenote-editor")
}

/// Returns the collapse direction arrow matching the docked edge (`›` on Right, `‹` on Left).
pub fn collapse_arrow_glyph(edge: DockEdge) -> &'static str {
    match edge {
        DockEdge::Right => "›",
        DockEdge::Left => "‹",
    }
}

/// Returns `true` if the protruding side tab rail should be placed on the left side of the card.
pub fn tab_rail_on_left(edge: DockEdge) -> bool {
    edge == DockEdge::Right
}

/// Custom `text_editor` key binding handling EdgeNote shortcuts without double-firing.
pub fn editor_key_binding(
    key_press: text_editor::KeyPress,
) -> Option<text_editor::Binding<Message>> {
    if !matches!(key_press.status, text_editor::Status::Focused { .. }) {
        return None;
    }

    if let Some(msg) = map_shortcut(
        &key_press.key,
        key_press.physical_key,
        key_press.modifiers,
        true,
    ) {
        return Some(text_editor::Binding::Custom(msg));
    }

    text_editor::Binding::from_key_press(key_press)
}

/// Renders the expanded floating card paired with the protruding `34 px` vertical side tab rail.
pub fn view(app: &EdgeNoteApp) -> Element<'_, Message> {
    let palette = app.palette();
    let edge = app.settings().edge;

    let rail = tab_rail_view(app, palette, edge);
    let card = floating_card_view(app, palette, edge);

    let expanded_row = if tab_rail_on_left(edge) {
        row![rail, card]
    } else {
        row![card, rail]
    };

    expanded_row
        .spacing(0)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

fn tab_rail_view(app: &EdgeNoteApp, palette: Palette, edge: DockEdge) -> Element<'_, Message> {
    let notes = &app.notes().notes;
    let active_id = &app.notes().active_id;
    let can_delete = app.can_delete_tab();

    let bold_tab_font = Font {
        weight: iced::font::Weight::Bold,
        ..Font::DEFAULT
    };

    let mut rail_col = column![].spacing(TAB_RAIL_SPACING).width(Length::Fill);

    for (index, note) in notes.iter().enumerate() {
        let label = (index + 1).to_string();
        let is_active = note.id == *active_id;
        let note_id = note.id.clone();

        let tab_element: Element<'_, Message> = if is_active && can_delete {
            let select_btn = button(
                container(text(label).size(TAB_LABEL_FONT_SIZE).font(bold_tab_font))
                    .width(Length::Fill)
                    .align_x(Horizontal::Center)
                    .align_y(Vertical::Center),
            )
            .width(Length::Fill)
            .padding(Padding::from([2, 4]))
            .style(move |_theme, status| tab_select_button_style(&palette, true, status))
            .on_press(Message::SelectTab(note_id.clone()));

            let close_btn = button(
                container(text("×").size(12))
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .align_x(Horizontal::Center)
                    .align_y(Vertical::Center),
            )
            .width(Length::Fixed(TAB_CLOSE_SIZE))
            .height(Length::Fixed(TAB_CLOSE_SIZE))
            .padding(0)
            .style(move |_theme, status| tab_close_button_style(&palette, status))
            .on_press(Message::DeleteTab(note_id));

            container(
                column![select_btn, close_btn]
                    .spacing(2)
                    .align_x(Alignment::Center)
                    .width(Length::Fill),
            )
            .width(Length::Fill)
            .padding(Padding::from([3, 0]))
            .style(move |_theme| tab_container_style(&palette, edge, true, false))
            .into()
        } else {
            button(
                container(text(label).size(TAB_LABEL_FONT_SIZE).font(bold_tab_font))
                    .width(Length::Fill)
                    .align_x(Horizontal::Center)
                    .align_y(Vertical::Center),
            )
            .width(Length::Fill)
            .padding(Padding::from([6, 0]))
            .style(move |_theme, status| tab_button_style(&palette, edge, is_active, status))
            .on_press(Message::SelectTab(note_id))
            .into()
        };

        let tab_element: Element<'_, Message> = if can_delete {
            mouse_area(tab_element)
                .on_middle_press(Message::DeleteTab(note.id.clone()))
                .into()
        } else {
            tab_element
        };

        rail_col = rail_col.push(tab_element);
    }

    if app.can_add_tab() {
        let add_btn = button(
            container(text("+").size(15).font(bold_tab_font))
                .width(Length::Fill)
                .height(Length::Fill)
                .align_x(Horizontal::Center)
                .align_y(Vertical::Center),
        )
        .width(Length::Fill)
        .height(Length::Fixed(TAB_ADD_HEIGHT))
        .padding(0)
        .style(move |_theme, status| tab_add_button_style(&palette, edge, status))
        .on_press(Message::AddTab);

        rail_col = rail_col.push(add_btn);
    }

    // Reserve 2 px on the outer side so tabs are 32 px wide inside the 34 px rail and flush to the card.
    let rail_padding = match edge {
        DockEdge::Right => Padding {
            top: TAB_RAIL_TOP_PADDING,
            right: 0.0,
            bottom: 8.0,
            left: 2.0,
        },
        DockEdge::Left => Padding {
            top: TAB_RAIL_TOP_PADDING,
            right: 2.0,
            bottom: 8.0,
            left: 0.0,
        },
    };

    container(rail_col)
        .width(Length::Fixed(TAB_RAIL_WIDTH as f32))
        .height(Length::Fill)
        .padding(rail_padding)
        .align_y(Vertical::Top)
        .into()
}

fn floating_card_view(app: &EdgeNoteApp, palette: Palette, edge: DockEdge) -> Element<'_, Message> {
    let header = header_view(app, palette, edge);

    let divider = container(Space::new())
        .width(Length::Fill)
        .height(Length::Fixed(1.0))
        .style(move |_theme| header_divider_style(&palette));

    let body: Element<'_, Message> = if app.view_mode() == ViewMode::Settings {
        settings::view(app)
    } else {
        editor_body_view(app, palette)
    };

    container(
        column![header, divider, body]
            .spacing(0)
            .width(Length::Fill)
            .height(Length::Fill),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .style(move |_theme| card_container_style(&palette))
    .into()
}

fn header_view(app: &EdgeNoteApp, palette: Palette, edge: DockEdge) -> Element<'_, Message> {
    let save_dot_color = app.save_dot_color();
    let pinned = app.settings().pinned;
    let in_settings = app.view_mode() == ViewMode::Settings;
    let copied = app.copy_feedback();

    let save_dot = container(Space::new())
        .width(Length::Fixed(SAVE_DOT_SIZE))
        .height(Length::Fixed(SAVE_DOT_SIZE))
        .style(move |_theme| dot_container_style(save_dot_color));

    let title_font = Font {
        weight: iced::font::Weight::Semibold,
        ..Font::DEFAULT
    };
    let title = text("EdgeNote")
        .size(TITLE_FONT_SIZE)
        .font(title_font)
        .color(palette.title_text);

    let mut left_group = row![save_dot, title].spacing(7).align_y(Alignment::Center);

    if copied {
        left_group = left_group.push(text("Copied").size(10.5).color(palette.save_dot_saved));
    } else if matches!(app.save_indicator(), SaveIndicator::Error(_)) {
        left_group = left_group.push(text("Save error").size(10.5).color(palette.save_dot_error));
    }

    let pin_btn = header_icon_button(
        if pinned { "●" } else { "○" },
        if pinned { "Unpin" } else { "Pin on top" },
        pinned,
        palette,
        Message::TogglePin,
    );

    let copy_btn = header_icon_button(
        if copied { "✓" } else { "❐" },
        "Copy all",
        copied,
        palette,
        Message::CopyAll,
    );

    let settings_btn = header_icon_button(
        "⚙",
        "Settings",
        in_settings,
        palette,
        Message::ToggleSettings,
    );

    let collapse_btn = header_icon_button(
        collapse_arrow_glyph(edge),
        "Collapse",
        false,
        palette,
        Message::Collapse,
    );

    let actions = row![pin_btn, copy_btn, settings_btn, collapse_btn]
        .spacing(HEADER_ACTION_SPACING)
        .align_y(Alignment::Center);

    container(
        row![left_group, space::horizontal(), actions]
            .align_y(Alignment::Center)
            .width(Length::Fill)
            .height(Length::Fill),
    )
    .width(Length::Fill)
    .height(Length::Fixed(HEADER_HEIGHT))
    .padding(Padding {
        top: 0.0,
        right: 8.0,
        bottom: 0.0,
        left: 14.0,
    })
    .style(move |_theme| header_container_style(&palette))
    .into()
}

fn header_icon_button<'a>(
    glyph: &'a str,
    label: &'a str,
    highlighted: bool,
    palette: Palette,
    msg: Message,
) -> Element<'a, Message> {
    let btn = button(
        container(text(glyph).size(13))
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(Horizontal::Center)
            .align_y(Vertical::Center),
    )
    .width(Length::Fixed(ICON_BUTTON_SIZE))
    .height(Length::Fixed(ICON_BUTTON_SIZE))
    .padding(0)
    .style(move |_theme, status| icon_button_style(&palette, highlighted, status))
    .on_press(msg);

    let tip = container(text(label).size(10.5).color(palette.title_text))
        .padding(Padding::from([3, 6]))
        .style(move |_theme| card_container_style(&palette));

    tooltip(btn, tip, tooltip::Position::Bottom).gap(4).into()
}

fn editor_body_view(app: &EdgeNoteApp, palette: Palette) -> Element<'_, Message> {
    let font_size = app.settings().font_size as f32;
    let body_min_height = (app.expanded_height().height as f32 - HEADER_HEIGHT - 26.0).max(72.0);

    let editor = text_editor(app.editor_content())
        .id(editor_widget_id())
        .placeholder("Write a quick note...")
        .size(font_size)
        .line_height(iced::widget::text::LineHeight::Relative(1.45))
        .padding(0)
        .min_height(body_min_height)
        .on_action(Message::EditorAction)
        .key_binding(editor_key_binding)
        .style(move |_theme, status| editor_style(&palette, status));

    let editor_box = container(editor).width(Length::Fill).padding(Padding {
        top: 10.0,
        right: 10.0,
        bottom: 14.0,
        left: 14.0,
    });

    scrollable(editor_box)
        .width(Length::Fill)
        .height(Length::Fill)
        .direction(scrollable::Direction::Vertical(
            scrollable::Scrollbar::new()
                .width(SCROLLBAR_WIDTH)
                .scroller_width(SCROLLBAR_WIDTH)
                .margin(2),
        ))
        .style(move |_theme, status| scrollable_style(&palette, status))
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use iced::keyboard::{key, Key, Modifiers};

    fn key_press(key: Key, physical: key::Code, modifiers: Modifiers) -> text_editor::KeyPress {
        text_editor::KeyPress {
            key: key.clone(),
            modified_key: key,
            physical_key: key::Physical::Code(physical),
            modifiers,
            text: None,
            status: text_editor::Status::Focused { is_hovered: false },
        }
    }

    #[test]
    fn rail_position_and_collapse_arrow_mirror_dock_edge() {
        assert!(tab_rail_on_left(DockEdge::Right));
        assert!(!tab_rail_on_left(DockEdge::Left));
        assert_eq!(collapse_arrow_glyph(DockEdge::Right), "›");
        assert_eq!(collapse_arrow_glyph(DockEdge::Left), "‹");
    }

    #[test]
    fn editor_key_binding_handles_escape_tab_and_command_shortcuts() {
        let esc = editor_key_binding(key_press(
            Key::Named(key::Named::Escape),
            key::Code::Escape,
            Modifiers::empty(),
        ));
        assert!(matches!(
            esc,
            Some(text_editor::Binding::Custom(Message::EscapePressed))
        ));

        let tab = editor_key_binding(key_press(
            Key::Named(key::Named::Tab),
            key::Code::Tab,
            Modifiers::empty(),
        ));
        assert!(matches!(
            tab,
            Some(text_editor::Binding::Custom(Message::InsertIndent))
        ));

        let add = editor_key_binding(key_press(
            Key::Character("t".into()),
            key::Code::KeyT,
            Modifiers::COMMAND,
        ));
        assert!(matches!(
            add,
            Some(text_editor::Binding::Custom(Message::AddTab))
        ));

        let undo = editor_key_binding(key_press(
            Key::Character("z".into()),
            key::Code::KeyZ,
            Modifiers::COMMAND,
        ));
        assert!(matches!(
            undo,
            Some(text_editor::Binding::Custom(Message::Undo))
        ));

        let redo = editor_key_binding(key_press(
            Key::Character("z".into()),
            key::Code::KeyZ,
            Modifiers::COMMAND | Modifiers::SHIFT,
        ));
        assert!(matches!(
            redo,
            Some(text_editor::Binding::Custom(Message::Redo))
        ));

        let tab_3 = editor_key_binding(key_press(
            Key::Character("3".into()),
            key::Code::Digit3,
            Modifiers::COMMAND,
        ));
        assert!(matches!(
            tab_3,
            Some(text_editor::Binding::Custom(Message::SelectTabIndex(2)))
        ));
    }

    #[test]
    fn editor_key_binding_ignores_unfocused_editor() {
        let mut kp = key_press(
            Key::Named(key::Named::Escape),
            key::Code::Escape,
            Modifiers::empty(),
        );
        kp.status = text_editor::Status::Active;
        assert!(editor_key_binding(kp).is_none());
    }

    #[test]
    fn card_view_renders_single_and_multi_tab_rails_cleanly() {
        let dir = std::env::temp_dir().join(format!("edgenote-card-test-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).expect("create temp test dir");
        let store = edgenote_core::storage::FileStore::new(&dir).expect("create FileStore");
        let mut app = EdgeNoteApp::new(store);
        app.expand();

        // Single-tab state (can_delete == false)
        assert!(!app.can_delete_tab());
        drop(view(&app));

        // Multi-tab state (can_delete == true -> tabs wrapped in middle-click mouse_area)
        assert!(app.add_tab().is_some());
        assert!(app.can_delete_tab());
        drop(view(&app));

        let _ = std::fs::remove_dir_all(&dir);
    }
}
