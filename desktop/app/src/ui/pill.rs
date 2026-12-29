//! Collapsed draggable edge pill ("Tompel") view matching `extension/stylesheet.css`.
//!
//! Renders the `14 / 22 / 26 × 64 px` rounded pill inside the `28 × 76 px` transparent
//! window, aligned flush to the docked screen edge (`Left` or `Right`), with the
//! `3 × 20/26 px` vertical handle bar and `4 × 4 px` `#e95420` has-content indicator dot.

use crate::state::{EdgeNoteApp, Message, ViewMode};
use crate::theme::{
    dot_container_style, pill_container_style, pill_handle_bar_style, PILL_BAR_HEIGHT_HOVER,
    PILL_BAR_HEIGHT_IDLE, PILL_BAR_WIDTH, PILL_DOT_SIZE,
};
use edgenote_core::layout::{
    DockEdge, PILL_HEIGHT, PILL_WIDTH_DRAG, PILL_WIDTH_HOVER, PILL_WIDTH_IDLE,
};
use iced::alignment::{Horizontal, Vertical};
use iced::widget::{column, container, mouse_area, Space};
use iced::{mouse, Alignment, Element, Length};

/// Vertical gap between the pill's handle bar and has-content dot (`.edgenote-pill-handle`).
pub const PILL_HANDLE_SPACING: f32 = 5.0;

/// Returns the rendered pill width in logical pixels for the given mode and hover state.
pub fn pill_visual_width(view_mode: ViewMode, hovered: bool) -> f32 {
    if view_mode == ViewMode::Dragging {
        PILL_WIDTH_DRAG as f32
    } else if hovered {
        PILL_WIDTH_HOVER as f32
    } else {
        PILL_WIDTH_IDLE as f32
    }
}

/// Returns the vertical grip handle bar height in logical pixels (`20 px` idle, `26 px` hover/drag).
pub fn pill_bar_height(view_mode: ViewMode, hovered: bool) -> f32 {
    if view_mode == ViewMode::Dragging || hovered {
        PILL_BAR_HEIGHT_HOVER
    } else {
        PILL_BAR_HEIGHT_IDLE
    }
}

/// Returns the horizontal alignment of the pill inside the `28 × 76 px` transparent pill window.
pub fn pill_horizontal_alignment(edge: DockEdge, view_mode: ViewMode) -> Horizontal {
    if view_mode == ViewMode::Dragging {
        Horizontal::Center
    } else {
        match edge {
            DockEdge::Left => Horizontal::Left,
            DockEdge::Right => Horizontal::Right,
        }
    }
}

/// Renders the collapsed or dragging edge pill view.
pub fn view(app: &EdgeNoteApp) -> Element<'_, Message> {
    let palette = app.palette();
    let edge = app.settings().edge;
    let view_mode = app.view_mode();
    let dragging = view_mode == ViewMode::Dragging;
    let hovered = app.pill_hovered();
    let active_visual = hovered || dragging;

    let width = pill_visual_width(view_mode, hovered);
    let bar_height = pill_bar_height(view_mode, hovered);

    let bar = container(Space::new())
        .width(Length::Fixed(PILL_BAR_WIDTH))
        .height(Length::Fixed(bar_height))
        .style(move |_theme| pill_handle_bar_style(&palette, active_visual));

    let mut handle_col = column![bar]
        .spacing(PILL_HANDLE_SPACING)
        .align_x(Alignment::Center);

    if app.has_any_content() {
        let dot = container(Space::new())
            .width(Length::Fixed(PILL_DOT_SIZE))
            .height(Length::Fixed(PILL_DOT_SIZE))
            .style(move |_theme| dot_container_style(palette.pill_dot));
        handle_col = handle_col.push(dot);
    }

    let pill_shell = container(handle_col)
        .width(Length::Fixed(width))
        .height(Length::Fixed(PILL_HEIGHT as f32))
        .align_x(Horizontal::Center)
        .align_y(Vertical::Center)
        .style(move |_theme| pill_container_style(&palette, edge, hovered, dragging));

    let interactive_pill = mouse_area(pill_shell)
        .on_enter(Message::PillHoverChanged(true))
        .on_exit(Message::PillHoverChanged(false))
        .on_press(Message::PillPress)
        .interaction(if dragging {
            mouse::Interaction::Grabbing
        } else {
            mouse::Interaction::Pointer
        });

    container(interactive_pill)
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(pill_horizontal_alignment(edge, view_mode))
        .align_y(Vertical::Center)
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pill_dimensions_match_stylesheet_and_layout_spec() {
        assert_eq!(pill_visual_width(ViewMode::Collapsed, false), 14.0);
        assert_eq!(pill_visual_width(ViewMode::Collapsed, true), 22.0);
        assert_eq!(pill_visual_width(ViewMode::Dragging, false), 26.0);
        assert_eq!(pill_visual_width(ViewMode::Dragging, true), 26.0);

        assert_eq!(pill_bar_height(ViewMode::Collapsed, false), 20.0);
        assert_eq!(pill_bar_height(ViewMode::Collapsed, true), 26.0);
        assert_eq!(pill_bar_height(ViewMode::Dragging, false), 26.0);
    }

    #[test]
    fn pill_alignment_flushes_to_docked_edge_and_centers_when_dragging() {
        assert_eq!(
            pill_horizontal_alignment(DockEdge::Right, ViewMode::Collapsed),
            Horizontal::Right
        );
        assert_eq!(
            pill_horizontal_alignment(DockEdge::Left, ViewMode::Collapsed),
            Horizontal::Left
        );
        assert_eq!(
            pill_horizontal_alignment(DockEdge::Right, ViewMode::Dragging),
            Horizontal::Center
        );
        assert_eq!(
            pill_horizontal_alignment(DockEdge::Left, ViewMode::Dragging),
            Horizontal::Center
        );
    }
}
