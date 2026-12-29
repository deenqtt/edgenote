//! Compact inline Settings panel rendered inside the floating card (zero extra windows).

use crate::state::{EdgeNoteApp, Message};
use crate::theme::{
    header_divider_style, scrollable_style, settings_chip_button_style, Palette, SCROLLBAR_WIDTH,
};
use edgenote_core::layout::{DockEdge, MAX_TOP_OFFSET_PERCENT, MIN_TOP_OFFSET_PERCENT};
use edgenote_core::settings::{
    ThemePreference, MAX_CARD_WIDTH, MAX_FONT_SIZE, MAX_MAX_HEIGHT_PERCENT, MIN_CARD_WIDTH,
    MIN_FONT_SIZE, MIN_MAX_HEIGHT_PERCENT,
};
use iced::alignment::{Horizontal, Vertical};
use iced::widget::{button, column, container, row, scrollable, space, text, Space};
use iced::{Alignment, Element, Font, Length, Padding};

/// Card width adjustment increment per stepper click (in logical pixels).
pub const CARD_WIDTH_STEP: i32 = 20;
/// Vertical top offset adjustment increment per stepper click (percentage points).
pub const TOP_OFFSET_STEP: i32 = 4;
/// Maximum auto-height adjustment increment per stepper click (percentage points).
pub const MAX_HEIGHT_STEP: i32 = 5;
/// Editor font size adjustment increment per stepper click (in logical pixels).
pub const FONT_SIZE_STEP: i32 = 1;

/// Formats a numeric setting value with its display unit (`px` or `%`).
pub fn format_setting_value(value: i32, unit: &str) -> String {
    format!("{value}{unit}")
}

/// Renders the inline Settings panel inside the floating card body.
pub fn view(app: &EdgeNoteApp) -> Element<'_, Message> {
    let palette = app.palette();
    let settings = app.settings();

    let back_btn = button(
        row![text("‹").size(14), text("Back").size(11.5)]
            .spacing(4)
            .align_y(Alignment::Center),
    )
    .padding(Padding::from([3, 8]))
    .style(move |_theme, status| settings_chip_button_style(&palette, false, status))
    .on_press(Message::CloseSettings);

    let esc_hint = text("Esc").size(10.5).color(palette.icon_fg);

    let subheader = container(
        row![back_btn, space::horizontal(), esc_hint]
            .align_y(Alignment::Center)
            .width(Length::Fill),
    )
    .padding(Padding {
        top: 8.0,
        right: 12.0,
        bottom: 6.0,
        left: 12.0,
    })
    .width(Length::Fill);

    let sub_divider = container(Space::new())
        .width(Length::Fill)
        .height(Length::Fixed(1.0))
        .style(move |_theme| header_divider_style(&palette));

    let edge_row = setting_row(
        "Docked Edge",
        palette,
        row![
            chip_button(
                "Left",
                settings.edge == DockEdge::Left,
                palette,
                Message::SetEdge(DockEdge::Left),
            ),
            chip_button(
                "Right",
                settings.edge == DockEdge::Right,
                palette,
                Message::SetEdge(DockEdge::Right),
            ),
        ]
        .spacing(4)
        .into(),
    );

    let width_row = setting_row(
        "Card Width",
        palette,
        stepper_control(
            format_setting_value(settings.card_width, " px"),
            settings.card_width > MIN_CARD_WIDTH,
            settings.card_width < MAX_CARD_WIDTH,
            palette,
            Message::AdjustCardWidth(-CARD_WIDTH_STEP),
            Message::AdjustCardWidth(CARD_WIDTH_STEP),
        ),
    );

    let offset_row = setting_row(
        "Top Offset",
        palette,
        stepper_control(
            format_setting_value(settings.top_offset_percent, "%"),
            settings.top_offset_percent > MIN_TOP_OFFSET_PERCENT,
            settings.top_offset_percent < MAX_TOP_OFFSET_PERCENT,
            palette,
            Message::AdjustTopOffset(-TOP_OFFSET_STEP),
            Message::AdjustTopOffset(TOP_OFFSET_STEP),
        ),
    );

    let max_height_row = setting_row(
        "Max Height",
        palette,
        stepper_control(
            format_setting_value(settings.max_height_percent, "%"),
            settings.max_height_percent > MIN_MAX_HEIGHT_PERCENT,
            settings.max_height_percent < MAX_MAX_HEIGHT_PERCENT,
            palette,
            Message::AdjustMaxHeight(-MAX_HEIGHT_STEP),
            Message::AdjustMaxHeight(MAX_HEIGHT_STEP),
        ),
    );

    let font_size_row = setting_row(
        "Font Size",
        palette,
        stepper_control(
            format_setting_value(settings.font_size, " px"),
            settings.font_size > MIN_FONT_SIZE,
            settings.font_size < MAX_FONT_SIZE,
            palette,
            Message::AdjustFontSize(-FONT_SIZE_STEP),
            Message::AdjustFontSize(FONT_SIZE_STEP),
        ),
    );

    let theme_row = setting_row(
        "Theme",
        palette,
        row![
            chip_button(
                "Auto",
                settings.theme == ThemePreference::Auto,
                palette,
                Message::SetThemePreference(ThemePreference::Auto),
            ),
            chip_button(
                "Dark",
                settings.theme == ThemePreference::Dark,
                palette,
                Message::SetThemePreference(ThemePreference::Dark),
            ),
            chip_button(
                "Light",
                settings.theme == ThemePreference::Light,
                palette,
                Message::SetThemePreference(ThemePreference::Light),
            ),
        ]
        .spacing(4)
        .into(),
    );

    let autostart_row = setting_row(
        "Launch at Login",
        palette,
        row![
            chip_button(
                "Off",
                !settings.autostart,
                palette,
                Message::SetAutostart(false),
            ),
            chip_button(
                "On",
                settings.autostart,
                palette,
                Message::SetAutostart(true),
            ),
        ]
        .spacing(4)
        .into(),
    );

    let rows = column![
        edge_row,
        width_row,
        offset_row,
        max_height_row,
        font_size_row,
        theme_row,
        autostart_row,
    ]
    .spacing(7)
    .padding(Padding {
        top: 10.0,
        right: 12.0,
        bottom: 12.0,
        left: 12.0,
    })
    .width(Length::Fill);

    let body_scroll = scrollable(rows)
        .width(Length::Fill)
        .height(Length::Fill)
        .direction(scrollable::Direction::Vertical(
            scrollable::Scrollbar::new()
                .width(SCROLLBAR_WIDTH)
                .scroller_width(SCROLLBAR_WIDTH)
                .margin(2),
        ))
        .style(move |_theme, status| scrollable_style(&palette, status));

    column![subheader, sub_divider, body_scroll]
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

fn setting_row<'a>(
    label: &'a str,
    palette: Palette,
    control: Element<'a, Message>,
) -> Element<'a, Message> {
    row![
        text(label).size(11.5).color(palette.title_text),
        space::horizontal(),
        control,
    ]
    .spacing(8)
    .align_y(Alignment::Center)
    .width(Length::Fill)
    .into()
}

fn chip_button<'a>(
    label: &'a str,
    selected: bool,
    palette: Palette,
    msg: Message,
) -> Element<'a, Message> {
    let font = if selected {
        Font {
            weight: iced::font::Weight::Semibold,
            ..Font::DEFAULT
        }
    } else {
        Font::DEFAULT
    };

    button(text(label).size(11).font(font))
        .padding(Padding::from([3, 7]))
        .style(move |_theme, status| settings_chip_button_style(&palette, selected, status))
        .on_press(msg)
        .into()
}

fn stepper_control<'a>(
    value_label: String,
    can_decrease: bool,
    can_increase: bool,
    palette: Palette,
    on_dec: Message,
    on_inc: Message,
) -> Element<'a, Message> {
    let dec_btn = button(
        container(text("−").size(12))
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(Horizontal::Center)
            .align_y(Vertical::Center),
    )
    .width(Length::Fixed(24.0))
    .height(Length::Fixed(22.0))
    .padding(0)
    .style(move |_theme, status| settings_chip_button_style(&palette, false, status))
    .on_press_maybe(can_decrease.then_some(on_dec));

    let inc_btn = button(
        container(text("+").size(12))
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(Horizontal::Center)
            .align_y(Vertical::Center),
    )
    .width(Length::Fixed(24.0))
    .height(Length::Fixed(22.0))
    .padding(0)
    .style(move |_theme, status| settings_chip_button_style(&palette, false, status))
    .on_press_maybe(can_increase.then_some(on_inc));

    let value_text = container(text(value_label).size(11.5).color(palette.title_text))
        .width(Length::Fixed(46.0))
        .align_x(Horizontal::Center);

    row![dec_btn, value_text, inc_btn]
        .spacing(4)
        .align_y(Alignment::Center)
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn step_constants_divide_ranges_cleanly_and_format_values() {
        const {
            assert!(CARD_WIDTH_STEP == 20);
            assert!((MAX_CARD_WIDTH - MIN_CARD_WIDTH) % CARD_WIDTH_STEP == 0);
            assert!(MAX_HEIGHT_STEP == 5);
            assert!((MAX_MAX_HEIGHT_PERCENT - MIN_MAX_HEIGHT_PERCENT) % MAX_HEIGHT_STEP == 0);
            assert!(FONT_SIZE_STEP == 1);
            assert!(TOP_OFFSET_STEP > 0);
        }

        assert_eq!(format_setting_value(320, " px"), "320 px");
        assert_eq!(format_setting_value(60, "%"), "60%");
    }
}
