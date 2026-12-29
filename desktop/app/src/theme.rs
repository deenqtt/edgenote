//! Exact Dark/Light design tokens and `iced` widget styles matching `extension/stylesheet.css`.

use edgenote_core::layout::DockEdge;
use edgenote_core::settings::ThemePreference;
use iced::border::{Border, Radius};
use iced::widget::{button, container, scrollable, text_editor};
use iced::{Background, Color, Shadow, Theme, Vector};

/// Card outer border radius in logical pixels (`.edgenote-card`).
pub const CARD_RADIUS: f32 = 16.0;
/// Header top corner radius in logical pixels (`.edgenote-header`).
pub const HEADER_RADIUS: f32 = 15.0;
/// Header height in logical pixels (`.edgenote-header`).
pub const HEADER_HEIGHT: f32 = 36.0;

/// Outer rounded corners for the docked collapsed pill (`.edgenote-pill-shell`).
pub const PILL_OUTER_RADIUS: f32 = 10.0;
/// All-around border radius while dragging the collapsed pill (`.edgenote-pill-dragging`).
pub const PILL_DRAGGING_RADIUS: f32 = 11.0;
/// Border thickness while dragging the collapsed pill (`.edgenote-pill-dragging`).
pub const PILL_DRAGGING_BORDER_WIDTH: f32 = 1.5;

/// Inner pill handle bar width in logical pixels (`.edgenote-pill-bar`).
pub const PILL_BAR_WIDTH: f32 = 3.0;
/// Inner pill handle bar height at rest in logical pixels.
pub const PILL_BAR_HEIGHT_IDLE: f32 = 20.0;
/// Inner pill handle bar height while hovered in logical pixels.
pub const PILL_BAR_HEIGHT_HOVER: f32 = 26.0;
/// Inner pill handle bar border radius in logical pixels.
pub const PILL_BAR_RADIUS: f32 = 2.0;
/// Has-content indicator dot diameter on the collapsed pill (`.edgenote-pill-dot`).
pub const PILL_DOT_SIZE: f32 = 4.0;

/// Header save-status indicator dot diameter (`.edgenote-save-dot`).
pub const SAVE_DOT_SIZE: f32 = 6.0;
/// Header title font size in logical pixels (`.edgenote-title`).
pub const TITLE_FONT_SIZE: f32 = 12.5;
/// Header icon button width/height in logical pixels (`.edgenote-icon-btn`).
pub const ICON_BUTTON_SIZE: f32 = 26.0;
/// Header icon button corner radius in logical pixels.
pub const ICON_BUTTON_RADIUS: f32 = 7.0;
/// Gap between header action icon buttons (`.edgenote-actions`).
pub const HEADER_ACTION_SPACING: f32 = 3.0;

/// Top padding of the protruding vertical binder tab rail (`.edgenote-tab-rail`).
pub const TAB_RAIL_TOP_PADDING: f32 = 14.0;
/// Vertical gap between binder tabs (`.edgenote-tab-rail`).
pub const TAB_RAIL_SPACING: f32 = 5.0;
/// Minimum binder tab width in logical pixels (`.edgenote-tab`).
pub const TAB_MIN_WIDTH: f32 = 32.0;
/// Outer corner radius for binder tabs and the `+` button.
pub const TAB_OUTER_RADIUS: f32 = 10.0;
/// Tab index label font size in logical pixels (`.edgenote-tab-label`).
pub const TAB_LABEL_FONT_SIZE: f32 = 11.5;
/// Tab close (`×`) button width/height in logical pixels (`.edgenote-tab-close`).
pub const TAB_CLOSE_SIZE: f32 = 18.0;
/// Tab close (`×`) button corner radius in logical pixels.
pub const TAB_CLOSE_RADIUS: f32 = 5.0;
/// Add (`+`) tab button height in logical pixels (`.edgenote-tab-add`).
pub const TAB_ADD_HEIGHT: f32 = 28.0;

/// Slim scrollbar handle width in logical pixels.
pub const SCROLLBAR_WIDTH: f32 = 5.0;

/// EdgeNote signature orange accent (`#e95420`).
pub const ACCENT_ORANGE: Color = Color::from_rgb(233.0 / 255.0, 84.0 / 255.0, 32.0 / 255.0);
/// EdgeNote lighter orange accent for dark-mode active labels (`#ff7849`).
pub const ACCENT_ORANGE_LIGHT: Color = Color::from_rgb(1.0, 120.0 / 255.0, 73.0 / 255.0);
/// Amber dot color while debounced save is pending (`#f59e0b`).
pub const SAVE_DOT_SAVING: Color = Color::from_rgb(245.0 / 255.0, 158.0 / 255.0, 11.0 / 255.0);

/// Complete RGBA color palette matching every Dark/Light token in `extension/stylesheet.css`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Palette {
    pub is_dark: bool,

    // Signature accents
    pub accent: Color,
    pub accent_light: Color,

    // Collapsed edge pill
    pub pill_bg: Color,
    pub pill_bg_hover: Color,
    pub pill_border: Color,
    pub pill_border_hover: Color,
    pub pill_border_dragging: Color,
    pub pill_shadow: Color,
    pub pill_bar: Color,
    pub pill_bar_hover: Color,
    pub pill_dot: Color,

    // Expanded card
    pub card_bg: Color,
    pub card_border: Color,
    pub card_shadow: Color,
    pub card_shadow_offset_y: f32,
    pub card_shadow_blur: f32,

    // Header
    pub header_bg: Color,
    pub header_border: Color,
    pub title_text: Color,

    // Editor
    pub editor_text: Color,
    pub editor_placeholder: Color,
    pub editor_selection: Color,

    // Header icon buttons
    pub icon_fg: Color,
    pub icon_hover_bg: Color,
    pub icon_hover_fg: Color,
    pub icon_pinned_bg: Color,
    pub icon_pinned_fg: Color,
    pub icon_pinned_hover_bg: Color,
    pub icon_pinned_hover_fg: Color,

    // Protruding binder tabs
    pub tab_bg: Color,
    pub tab_border: Color,
    pub tab_shadow: Color,
    pub tab_shadow_offset_x: f32,
    pub tab_shadow_blur: f32,
    pub tab_hover_bg: Color,
    pub tab_hover_border: Color,
    pub tab_active_bg: Color,
    pub tab_active_border: Color,
    pub tab_label: Color,
    pub tab_active_label: Color,
    pub tab_close_fg: Color,
    pub tab_close_hover_bg: Color,
    pub tab_close_hover_fg: Color,

    // Add tab (`+`) button
    pub tab_add_bg: Color,
    pub tab_add_border: Color,
    pub tab_add_fg: Color,
    pub tab_add_hover_bg: Color,
    pub tab_add_hover_border: Color,
    pub tab_add_hover_fg: Color,

    // Status dot & scrollbar
    pub save_dot_saved: Color,
    pub save_dot_saving: Color,
    pub save_dot_error: Color,
    pub scrollbar_handle: Color,
    pub scrollbar_handle_active: Color,
}

impl Palette {
    /// Exact Dark theme palette from `.edgenote-dark` in `extension/stylesheet.css`.
    pub fn dark() -> Self {
        Self {
            is_dark: true,

            accent: ACCENT_ORANGE,
            accent_light: ACCENT_ORANGE_LIGHT,

            pill_bg: Color::from_rgba8(35, 37, 44, 0.90),
            pill_bg_hover: Color::from_rgba8(50, 52, 61, 0.96),
            pill_border: Color::from_rgba8(255, 255, 255, 0.16),
            pill_border_hover: Color::from_rgba8(255, 255, 255, 0.24),
            pill_border_dragging: ACCENT_ORANGE,
            pill_shadow: Color::from_rgba8(0, 0, 0, 0.42),
            pill_bar: Color::from_rgba8(255, 255, 255, 0.48),
            pill_bar_hover: ACCENT_ORANGE,
            pill_dot: ACCENT_ORANGE,

            card_bg: Color::from_rgba8(35, 36, 42, 0.96),
            card_border: Color::from_rgba8(255, 255, 255, 0.14),
            card_shadow: Color::from_rgba8(0, 0, 0, 0.55),
            card_shadow_offset_y: 16.0,
            card_shadow_blur: 40.0,

            header_bg: Color::from_rgba8(43, 45, 53, 0.90),
            header_border: Color::from_rgba8(255, 255, 255, 0.08),
            title_text: Color::from_rgb8(0xf3, 0xf4, 0xf6),

            editor_text: Color::from_rgb8(0xf3, 0xf4, 0xf6),
            editor_placeholder: Color::from_rgba8(156, 163, 175, 0.56),
            editor_selection: Color::from_rgba8(233, 84, 32, 0.30),

            icon_fg: Color::from_rgb8(0x9c, 0xa3, 0xaf),
            icon_hover_bg: Color::from_rgba8(255, 255, 255, 0.10),
            icon_hover_fg: Color::from_rgb8(0xf3, 0xf4, 0xf6),
            icon_pinned_bg: Color::from_rgba8(233, 84, 32, 0.24),
            icon_pinned_fg: ACCENT_ORANGE_LIGHT,
            icon_pinned_hover_bg: Color::from_rgba8(233, 84, 32, 0.34),
            icon_pinned_hover_fg: Color::from_rgb8(0xff, 0x94, 0x70),

            tab_bg: Color::from_rgba8(28, 30, 36, 0.86),
            tab_border: Color::from_rgba8(255, 255, 255, 0.10),
            tab_shadow: Color::from_rgba8(0, 0, 0, 0.28),
            tab_shadow_offset_x: 3.0,
            tab_shadow_blur: 12.0,
            tab_hover_bg: Color::from_rgba8(44, 46, 55, 0.94),
            tab_hover_border: Color::from_rgba8(255, 255, 255, 0.18),
            tab_active_bg: Color::from_rgba8(39, 41, 48, 0.98),
            tab_active_border: Color::from_rgba8(233, 84, 32, 0.55),
            tab_label: Color::from_rgb8(0x9c, 0xa3, 0xaf),
            tab_active_label: ACCENT_ORANGE_LIGHT,
            tab_close_fg: Color::from_rgb8(0x9c, 0xa3, 0xaf),
            tab_close_hover_bg: Color::from_rgba8(239, 68, 68, 0.24),
            tab_close_hover_fg: Color::from_rgb8(0xfc, 0xa5, 0xa5),

            tab_add_bg: Color::from_rgba8(28, 30, 36, 0.78),
            tab_add_border: Color::from_rgba8(255, 255, 255, 0.10),
            tab_add_fg: Color::from_rgb8(0x9c, 0xa3, 0xaf),
            tab_add_hover_bg: Color::from_rgba8(233, 84, 32, 0.22),
            tab_add_hover_border: Color::from_rgba8(233, 84, 32, 0.45),
            tab_add_hover_fg: Color::from_rgb8(0xff, 0x94, 0x70),

            save_dot_saved: Color::from_rgb8(0x4a, 0xde, 0x80),
            save_dot_saving: SAVE_DOT_SAVING,
            save_dot_error: Color::from_rgb8(0xf8, 0x71, 0x71),
            scrollbar_handle: Color::from_rgba8(148, 163, 184, 0.40),
            scrollbar_handle_active: Color::from_rgba8(233, 84, 32, 0.72),
        }
    }

    /// Exact Light theme palette from `.edgenote-light` in `extension/stylesheet.css`.
    pub fn light() -> Self {
        Self {
            is_dark: false,

            accent: ACCENT_ORANGE,
            accent_light: ACCENT_ORANGE_LIGHT,

            pill_bg: Color::from_rgba8(248, 250, 252, 0.94),
            pill_bg_hover: Color::from_rgba8(255, 255, 255, 0.98),
            pill_border: Color::from_rgba8(15, 23, 42, 0.14),
            pill_border_hover: Color::from_rgba8(15, 23, 42, 0.22),
            pill_border_dragging: ACCENT_ORANGE,
            pill_shadow: Color::from_rgba8(15, 23, 42, 0.14),
            pill_bar: Color::from_rgba8(15, 23, 42, 0.34),
            pill_bar_hover: ACCENT_ORANGE,
            pill_dot: ACCENT_ORANGE,

            card_bg: Color::from_rgba8(255, 255, 255, 0.97),
            card_border: Color::from_rgba8(15, 23, 42, 0.12),
            card_shadow: Color::from_rgba8(15, 23, 42, 0.18),
            card_shadow_offset_y: 14.0,
            card_shadow_blur: 36.0,

            header_bg: Color::from_rgba8(244, 246, 250, 0.94),
            header_border: Color::from_rgba8(15, 23, 42, 0.08),
            title_text: Color::from_rgb8(0x18, 0x18, 0x1b),

            editor_text: Color::from_rgb8(0x18, 0x18, 0x1b),
            editor_placeholder: Color::from_rgba8(100, 116, 139, 0.65),
            editor_selection: Color::from_rgba8(233, 84, 32, 0.22),

            icon_fg: Color::from_rgb8(0x64, 0x74, 0x8b),
            icon_hover_bg: Color::from_rgba8(15, 23, 42, 0.08),
            icon_hover_fg: Color::from_rgb8(0x18, 0x18, 0x1b),
            icon_pinned_bg: Color::from_rgba8(233, 84, 32, 0.16),
            icon_pinned_fg: ACCENT_ORANGE,
            icon_pinned_hover_bg: Color::from_rgba8(233, 84, 32, 0.24),
            icon_pinned_hover_fg: Color::from_rgb8(0xd9, 0x46, 0x12),

            tab_bg: Color::from_rgba8(241, 245, 249, 0.90),
            tab_border: Color::from_rgba8(15, 23, 42, 0.11),
            tab_shadow: Color::from_rgba8(15, 23, 42, 0.10),
            tab_shadow_offset_x: 2.0,
            tab_shadow_blur: 10.0,
            tab_hover_bg: Color::from_rgba8(255, 255, 255, 0.98),
            tab_hover_border: Color::from_rgba8(15, 23, 42, 0.20),
            tab_active_bg: Color::from_rgba8(255, 255, 255, 0.99),
            tab_active_border: Color::from_rgba8(233, 84, 32, 0.55),
            tab_label: Color::from_rgb8(0x64, 0x74, 0x8b),
            tab_active_label: ACCENT_ORANGE,
            tab_close_fg: Color::from_rgb8(0x64, 0x74, 0x8b),
            tab_close_hover_bg: Color::from_rgba8(239, 68, 68, 0.16),
            tab_close_hover_fg: Color::from_rgb8(0xdc, 0x26, 0x26),

            tab_add_bg: Color::from_rgba8(241, 245, 249, 0.85),
            tab_add_border: Color::from_rgba8(15, 23, 42, 0.11),
            tab_add_fg: Color::from_rgb8(0x64, 0x74, 0x8b),
            tab_add_hover_bg: Color::from_rgba8(233, 84, 32, 0.14),
            tab_add_hover_border: Color::from_rgba8(233, 84, 32, 0.42),
            tab_add_hover_fg: ACCENT_ORANGE,

            save_dot_saved: Color::from_rgb8(0x16, 0xa3, 0x4a),
            save_dot_saving: SAVE_DOT_SAVING,
            save_dot_error: Color::from_rgb8(0xdc, 0x26, 0x26),
            scrollbar_handle: Color::from_rgba8(148, 163, 184, 0.40),
            scrollbar_handle_active: Color::from_rgba8(233, 84, 32, 0.72),
        }
    }

    /// Resolves the active palette from user theme preference and OS dark-mode flag.
    pub fn resolve(preference: ThemePreference, system_is_dark: bool) -> Self {
        match preference {
            ThemePreference::Dark => Self::dark(),
            ThemePreference::Light => Self::light(),
            ThemePreference::Auto => {
                if system_is_dark {
                    Self::dark()
                } else {
                    Self::light()
                }
            }
        }
    }

    /// Returns the base `iced::Theme` matching this palette's polarity.
    pub fn iced_theme(&self) -> Theme {
        if self.is_dark {
            Theme::Dark
        } else {
            Theme::Light
        }
    }
}

/// Detects whether the host OS currently prefers dark appearance via `dark-light`.
pub fn detect_system_is_dark() -> bool {
    matches!(dark_light::detect(), Ok(dark_light::Mode::Dark))
}

/// Outer-edge corner radii (`10px` on inner/free corners, `0px` on flush edge).
pub fn edge_outer_radius(edge: DockEdge, radius: f32) -> Radius {
    match edge {
        DockEdge::Right => Radius {
            top_left: radius,
            top_right: 0.0,
            bottom_right: 0.0,
            bottom_left: radius,
        },
        DockEdge::Left => Radius {
            top_left: 0.0,
            top_right: radius,
            bottom_right: radius,
            bottom_left: 0.0,
        },
    }
}

/// Container style for the collapsed edge pill (`.edgenote-pill-shell`).
pub fn pill_container_style(
    palette: &Palette,
    edge: DockEdge,
    hovered: bool,
    dragging: bool,
) -> container::Style {
    let background = if hovered || dragging {
        palette.pill_bg_hover
    } else {
        palette.pill_bg
    };

    let (border_color, border_width, radius) = if dragging {
        (
            palette.pill_border_dragging,
            PILL_DRAGGING_BORDER_WIDTH,
            Radius::from(PILL_DRAGGING_RADIUS),
        )
    } else {
        let color = if hovered {
            palette.pill_border_hover
        } else {
            palette.pill_border
        };
        (color, 1.0, edge_outer_radius(edge, PILL_OUTER_RADIUS))
    };

    container::Style {
        background: Some(Background::Color(background)),
        border: Border {
            color: border_color,
            width: border_width,
            radius,
        },
        shadow: Shadow {
            color: palette.pill_shadow,
            offset: Vector::new(0.0, 6.0),
            blur_radius: 18.0,
        },
        ..container::Style::default()
    }
}

/// Container style for the pill's vertical grip handle bar (`.edgenote-pill-bar`).
pub fn pill_handle_bar_style(palette: &Palette, hovered: bool) -> container::Style {
    container::Style {
        background: Some(Background::Color(if hovered {
            palette.pill_bar_hover
        } else {
            palette.pill_bar
        })),
        border: Border {
            radius: Radius::from(PILL_BAR_RADIUS),
            ..Border::default()
        },
        ..container::Style::default()
    }
}

/// Container style for a circular status dot (pill content dot or header save dot).
pub fn dot_container_style(color: Color) -> container::Style {
    container::Style {
        background: Some(Background::Color(color)),
        border: Border {
            radius: Radius::from(99.0),
            ..Border::default()
        },
        ..container::Style::default()
    }
}

/// Container style for the expanded floating card (`.edgenote-card`).
pub fn card_container_style(palette: &Palette) -> container::Style {
    container::Style {
        text_color: Some(palette.editor_text),
        background: Some(Background::Color(palette.card_bg)),
        border: Border {
            color: palette.card_border,
            width: 1.0,
            radius: Radius::from(CARD_RADIUS),
        },
        shadow: Shadow {
            color: palette.card_shadow,
            offset: Vector::new(0.0, palette.card_shadow_offset_y),
            blur_radius: palette.card_shadow_blur,
        },
        ..container::Style::default()
    }
}

/// Container style for the 36 px card header bar (`.edgenote-header`).
pub fn header_container_style(palette: &Palette) -> container::Style {
    container::Style {
        text_color: Some(palette.title_text),
        background: Some(Background::Color(palette.header_bg)),
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: Radius {
                top_left: HEADER_RADIUS,
                top_right: HEADER_RADIUS,
                bottom_right: 0.0,
                bottom_left: 0.0,
            },
        },
        ..container::Style::default()
    }
}

/// Container style for the 1 px divider below the header bar.
pub fn header_divider_style(palette: &Palette) -> container::Style {
    container::Style {
        background: Some(Background::Color(palette.header_border)),
        ..container::Style::default()
    }
}

/// Button style for header icon actions (`.edgenote-icon-btn` & `.edgenote-icon-btn-pinned`).
pub fn icon_button_style(palette: &Palette, pinned: bool, status: button::Status) -> button::Style {
    let is_hover = matches!(status, button::Status::Hovered | button::Status::Pressed);
    let (background, text_color) = match (pinned, is_hover) {
        (true, true) => (
            Some(Background::Color(palette.icon_pinned_hover_bg)),
            palette.icon_pinned_hover_fg,
        ),
        (true, false) => (
            Some(Background::Color(palette.icon_pinned_bg)),
            palette.icon_pinned_fg,
        ),
        (false, true) => (
            Some(Background::Color(palette.icon_hover_bg)),
            palette.icon_hover_fg,
        ),
        (false, false) => (None, palette.icon_fg),
    };

    button::Style {
        background,
        text_color,
        border: Border {
            radius: Radius::from(ICON_BUTTON_RADIUS),
            ..Border::default()
        },
        ..button::Style::default()
    }
}

/// Container style for a protruding vertical binder tab (`.edgenote-tab` / `.edgenote-tab-active`).
pub fn tab_container_style(
    palette: &Palette,
    edge: DockEdge,
    active: bool,
    hovered: bool,
) -> container::Style {
    let (bg, border_color) = if active {
        (palette.tab_active_bg, palette.tab_active_border)
    } else if hovered {
        (palette.tab_hover_bg, palette.tab_hover_border)
    } else {
        (palette.tab_bg, palette.tab_border)
    };

    let shadow_x = match edge {
        DockEdge::Right => -palette.tab_shadow_offset_x,
        DockEdge::Left => palette.tab_shadow_offset_x,
    };

    container::Style {
        text_color: Some(if active {
            palette.tab_active_label
        } else {
            palette.tab_label
        }),
        background: Some(Background::Color(bg)),
        border: Border {
            color: border_color,
            width: 1.0,
            radius: edge_outer_radius(edge, TAB_OUTER_RADIUS),
        },
        shadow: Shadow {
            color: palette.tab_shadow,
            offset: Vector::new(shadow_x, 4.0),
            blur_radius: palette.tab_shadow_blur,
        },
        ..container::Style::default()
    }
}

/// Button style for a binder tab rendered as a single interactive button.
pub fn tab_button_style(
    palette: &Palette,
    edge: DockEdge,
    active: bool,
    status: button::Status,
) -> button::Style {
    let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
    let surface = tab_container_style(palette, edge, active, hovered);
    button::Style {
        background: surface.background,
        text_color: if active {
            palette.tab_active_label
        } else {
            palette.tab_label
        },
        border: surface.border,
        shadow: surface.shadow,
        ..button::Style::default()
    }
}

/// Transparent hit-area button style for the tab index number inside a tab container.
pub fn tab_select_button_style(
    palette: &Palette,
    active: bool,
    _status: button::Status,
) -> button::Style {
    button::Style {
        background: None,
        text_color: if active {
            palette.tab_active_label
        } else {
            palette.tab_label
        },
        ..button::Style::default()
    }
}

/// Button style for the active tab's `×` close button (`.edgenote-tab-close`).
pub fn tab_close_button_style(palette: &Palette, status: button::Status) -> button::Style {
    let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
    button::Style {
        background: hovered.then_some(Background::Color(palette.tab_close_hover_bg)),
        text_color: if hovered {
            palette.tab_close_hover_fg
        } else {
            palette.tab_close_fg
        },
        border: Border {
            radius: Radius::from(TAB_CLOSE_RADIUS),
            ..Border::default()
        },
        ..button::Style::default()
    }
}

/// Button style for the `+` add-note button below the binder tabs (`.edgenote-tab-add`).
pub fn tab_add_button_style(
    palette: &Palette,
    edge: DockEdge,
    status: button::Status,
) -> button::Style {
    let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
    let (bg, border_color, fg) = if hovered {
        (
            palette.tab_add_hover_bg,
            palette.tab_add_hover_border,
            palette.tab_add_hover_fg,
        )
    } else {
        (
            palette.tab_add_bg,
            palette.tab_add_border,
            palette.tab_add_fg,
        )
    };

    button::Style {
        background: Some(Background::Color(bg)),
        text_color: fg,
        border: Border {
            color: border_color,
            width: 1.0,
            radius: edge_outer_radius(edge, TAB_OUTER_RADIUS),
        },
        ..button::Style::default()
    }
}

/// Button style for inline Settings overlay toggle chips and stepper buttons.
pub fn settings_chip_button_style(
    palette: &Palette,
    selected: bool,
    status: button::Status,
) -> button::Style {
    let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
    let (bg, border_color, fg) = match (selected, hovered) {
        (true, true) => (
            palette.icon_pinned_hover_bg,
            palette.tab_active_border,
            palette.icon_pinned_hover_fg,
        ),
        (true, false) => (
            palette.icon_pinned_bg,
            palette.tab_active_border,
            palette.icon_pinned_fg,
        ),
        (false, true) => (
            palette.icon_hover_bg,
            palette.pill_border_hover,
            palette.icon_hover_fg,
        ),
        (false, false) => (palette.tab_bg, palette.card_border, palette.icon_fg),
    };

    button::Style {
        background: Some(Background::Color(bg)),
        text_color: fg,
        border: Border {
            color: border_color,
            width: 1.0,
            radius: Radius::from(ICON_BUTTON_RADIUS),
        },
        ..button::Style::default()
    }
}

/// Multiline `text_editor` style with transparent surface over the card body.
pub fn editor_style(palette: &Palette, _status: text_editor::Status) -> text_editor::Style {
    text_editor::Style {
        background: Background::Color(Color::TRANSPARENT),
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: Radius::from(0.0),
        },
        placeholder: palette.editor_placeholder,
        value: palette.editor_text,
        selection: palette.editor_selection,
    }
}

/// Slim rounded scrollbar style matching `.edgenote-scroll StScrollBar`.
pub fn scrollable_style(palette: &Palette, status: scrollable::Status) -> scrollable::Style {
    let vertical_active = matches!(
        status,
        scrollable::Status::Hovered {
            is_vertical_scrollbar_hovered: true,
            ..
        } | scrollable::Status::Dragged {
            is_vertical_scrollbar_dragged: true,
            ..
        }
    );
    let horizontal_active = matches!(
        status,
        scrollable::Status::Hovered {
            is_horizontal_scrollbar_hovered: true,
            ..
        } | scrollable::Status::Dragged {
            is_horizontal_scrollbar_dragged: true,
            ..
        }
    );

    let make_rail = |active: bool| scrollable::Rail {
        background: None,
        border: Border::default(),
        scroller: scrollable::Scroller {
            background: Background::Color(if active {
                palette.scrollbar_handle_active
            } else {
                palette.scrollbar_handle
            }),
            border: Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: Radius::from(99.0),
            },
        },
    };

    scrollable::Style {
        container: container::Style::default(),
        vertical_rail: make_rail(vertical_active),
        horizontal_rail: make_rail(horizontal_active),
        gap: None,
        auto_scroll: scrollable::AutoScroll {
            background: Background::Color(palette.card_bg),
            border: Border {
                color: palette.card_border,
                width: 1.0,
                radius: Radius::from(99.0),
            },
            shadow: Shadow::default(),
            icon: palette.icon_fg,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_color_eq(actual: Color, expected: Color) {
        const EPS: f32 = 1e-5;
        assert!(
            (actual.r - expected.r).abs() < EPS
                && (actual.g - expected.g).abs() < EPS
                && (actual.b - expected.b).abs() < EPS
                && (actual.a - expected.a).abs() < EPS,
            "color mismatch: actual={actual:?}, expected={expected:?}"
        );
    }

    #[test]
    fn dark_palette_matches_stylesheet_css_verbatim() {
        let p = Palette::dark();
        assert!(p.is_dark);
        assert_eq!(p.iced_theme(), Theme::Dark);

        // Accents
        assert_color_eq(p.accent, Color::from_rgb8(0xe9, 0x54, 0x20));
        assert_color_eq(p.accent_light, Color::from_rgb8(0xff, 0x78, 0x49));

        // Pill
        assert_color_eq(p.pill_bg, Color::from_rgba8(35, 37, 44, 0.90));
        assert_color_eq(p.pill_bg_hover, Color::from_rgba8(50, 52, 61, 0.96));
        assert_color_eq(p.pill_border, Color::from_rgba8(255, 255, 255, 0.16));
        assert_color_eq(p.pill_border_hover, Color::from_rgba8(255, 255, 255, 0.24));
        assert_color_eq(p.pill_border_dragging, Color::from_rgb8(0xe9, 0x54, 0x20));
        assert_color_eq(p.pill_shadow, Color::from_rgba8(0, 0, 0, 0.42));
        assert_color_eq(p.pill_bar, Color::from_rgba8(255, 255, 255, 0.48));
        assert_color_eq(p.pill_bar_hover, Color::from_rgb8(0xe9, 0x54, 0x20));
        assert_color_eq(p.pill_dot, Color::from_rgb8(0xe9, 0x54, 0x20));

        // Card & Header
        assert_color_eq(p.card_bg, Color::from_rgba8(35, 36, 42, 0.96));
        assert_color_eq(p.card_border, Color::from_rgba8(255, 255, 255, 0.14));
        assert_color_eq(p.card_shadow, Color::from_rgba8(0, 0, 0, 0.55));
        assert_color_eq(p.header_bg, Color::from_rgba8(43, 45, 53, 0.90));
        assert_color_eq(p.header_border, Color::from_rgba8(255, 255, 255, 0.08));
        assert_color_eq(p.title_text, Color::from_rgb8(0xf3, 0xf4, 0xf6));
        assert_color_eq(p.editor_text, Color::from_rgb8(0xf3, 0xf4, 0xf6));
        assert_color_eq(p.editor_placeholder, Color::from_rgba8(156, 163, 175, 0.56));

        // Icon buttons
        assert_color_eq(p.icon_fg, Color::from_rgb8(0x9c, 0xa3, 0xaf));
        assert_color_eq(p.icon_hover_bg, Color::from_rgba8(255, 255, 255, 0.10));
        assert_color_eq(p.icon_hover_fg, Color::from_rgb8(0xf3, 0xf4, 0xf6));
        assert_color_eq(p.icon_pinned_bg, Color::from_rgba8(233, 84, 32, 0.24));
        assert_color_eq(p.icon_pinned_fg, Color::from_rgb8(0xff, 0x78, 0x49));
        assert_color_eq(p.icon_pinned_hover_bg, Color::from_rgba8(233, 84, 32, 0.34));
        assert_color_eq(p.icon_pinned_hover_fg, Color::from_rgb8(0xff, 0x94, 0x70));

        // Binder tabs & add button
        assert_color_eq(p.tab_bg, Color::from_rgba8(28, 30, 36, 0.86));
        assert_color_eq(p.tab_border, Color::from_rgba8(255, 255, 255, 0.10));
        assert_color_eq(p.tab_shadow, Color::from_rgba8(0, 0, 0, 0.28));
        assert_color_eq(p.tab_hover_bg, Color::from_rgba8(44, 46, 55, 0.94));
        assert_color_eq(p.tab_hover_border, Color::from_rgba8(255, 255, 255, 0.18));
        assert_color_eq(p.tab_active_bg, Color::from_rgba8(39, 41, 48, 0.98));
        assert_color_eq(p.tab_active_border, Color::from_rgba8(233, 84, 32, 0.55));
        assert_color_eq(p.tab_label, Color::from_rgb8(0x9c, 0xa3, 0xaf));
        assert_color_eq(p.tab_active_label, Color::from_rgb8(0xff, 0x78, 0x49));
        assert_color_eq(p.tab_close_fg, Color::from_rgb8(0x9c, 0xa3, 0xaf));
        assert_color_eq(p.tab_close_hover_bg, Color::from_rgba8(239, 68, 68, 0.24));
        assert_color_eq(p.tab_close_hover_fg, Color::from_rgb8(0xfc, 0xa5, 0xa5));
        assert_color_eq(p.tab_add_bg, Color::from_rgba8(28, 30, 36, 0.78));
        assert_color_eq(p.tab_add_border, Color::from_rgba8(255, 255, 255, 0.10));
        assert_color_eq(p.tab_add_fg, Color::from_rgb8(0x9c, 0xa3, 0xaf));
        assert_color_eq(p.tab_add_hover_bg, Color::from_rgba8(233, 84, 32, 0.22));
        assert_color_eq(p.tab_add_hover_border, Color::from_rgba8(233, 84, 32, 0.45));
        assert_color_eq(p.tab_add_hover_fg, Color::from_rgb8(0xff, 0x94, 0x70));

        // Status dot & scrollbar
        assert_color_eq(p.save_dot_saved, Color::from_rgb8(0x4a, 0xde, 0x80));
        assert_color_eq(p.save_dot_saving, Color::from_rgb8(0xf5, 0x9e, 0x0b));
        assert_color_eq(p.scrollbar_handle, Color::from_rgba8(148, 163, 184, 0.40));
        assert_color_eq(
            p.scrollbar_handle_active,
            Color::from_rgba8(233, 84, 32, 0.72),
        );
    }

    #[test]
    fn light_palette_matches_stylesheet_css_verbatim() {
        let p = Palette::light();
        assert!(!p.is_dark);
        assert_eq!(p.iced_theme(), Theme::Light);

        // Pill
        assert_color_eq(p.pill_bg, Color::from_rgba8(248, 250, 252, 0.94));
        assert_color_eq(p.pill_bg_hover, Color::from_rgba8(255, 255, 255, 0.98));
        assert_color_eq(p.pill_border, Color::from_rgba8(15, 23, 42, 0.14));
        assert_color_eq(p.pill_border_hover, Color::from_rgba8(15, 23, 42, 0.22));
        assert_color_eq(p.pill_border_dragging, Color::from_rgb8(0xe9, 0x54, 0x20));
        assert_color_eq(p.pill_shadow, Color::from_rgba8(15, 23, 42, 0.14));
        assert_color_eq(p.pill_bar, Color::from_rgba8(15, 23, 42, 0.34));
        assert_color_eq(p.pill_bar_hover, Color::from_rgb8(0xe9, 0x54, 0x20));
        assert_color_eq(p.pill_dot, Color::from_rgb8(0xe9, 0x54, 0x20));

        // Card & Header
        assert_color_eq(p.card_bg, Color::from_rgba8(255, 255, 255, 0.97));
        assert_color_eq(p.card_border, Color::from_rgba8(15, 23, 42, 0.12));
        assert_color_eq(p.card_shadow, Color::from_rgba8(15, 23, 42, 0.18));
        assert_color_eq(p.header_bg, Color::from_rgba8(244, 246, 250, 0.94));
        assert_color_eq(p.header_border, Color::from_rgba8(15, 23, 42, 0.08));
        assert_color_eq(p.title_text, Color::from_rgb8(0x18, 0x18, 0x1b));
        assert_color_eq(p.editor_text, Color::from_rgb8(0x18, 0x18, 0x1b));
        assert_color_eq(p.editor_placeholder, Color::from_rgba8(100, 116, 139, 0.65));

        // Icon buttons
        assert_color_eq(p.icon_fg, Color::from_rgb8(0x64, 0x74, 0x8b));
        assert_color_eq(p.icon_hover_bg, Color::from_rgba8(15, 23, 42, 0.08));
        assert_color_eq(p.icon_hover_fg, Color::from_rgb8(0x18, 0x18, 0x1b));
        assert_color_eq(p.icon_pinned_bg, Color::from_rgba8(233, 84, 32, 0.16));
        assert_color_eq(p.icon_pinned_fg, Color::from_rgb8(0xe9, 0x54, 0x20));
        assert_color_eq(p.icon_pinned_hover_bg, Color::from_rgba8(233, 84, 32, 0.24));
        assert_color_eq(p.icon_pinned_hover_fg, Color::from_rgb8(0xd9, 0x46, 0x12));

        // Binder tabs & add button
        assert_color_eq(p.tab_bg, Color::from_rgba8(241, 245, 249, 0.90));
        assert_color_eq(p.tab_border, Color::from_rgba8(15, 23, 42, 0.11));
        assert_color_eq(p.tab_shadow, Color::from_rgba8(15, 23, 42, 0.10));
        assert_color_eq(p.tab_hover_bg, Color::from_rgba8(255, 255, 255, 0.98));
        assert_color_eq(p.tab_hover_border, Color::from_rgba8(15, 23, 42, 0.20));
        assert_color_eq(p.tab_active_bg, Color::from_rgba8(255, 255, 255, 0.99));
        assert_color_eq(p.tab_active_border, Color::from_rgba8(233, 84, 32, 0.55));
        assert_color_eq(p.tab_label, Color::from_rgb8(0x64, 0x74, 0x8b));
        assert_color_eq(p.tab_active_label, Color::from_rgb8(0xe9, 0x54, 0x20));
        assert_color_eq(p.tab_close_fg, Color::from_rgb8(0x64, 0x74, 0x8b));
        assert_color_eq(p.tab_close_hover_bg, Color::from_rgba8(239, 68, 68, 0.16));
        assert_color_eq(p.tab_close_hover_fg, Color::from_rgb8(0xdc, 0x26, 0x26));
        assert_color_eq(p.tab_add_bg, Color::from_rgba8(241, 245, 249, 0.85));
        assert_color_eq(p.tab_add_border, Color::from_rgba8(15, 23, 42, 0.11));
        assert_color_eq(p.tab_add_fg, Color::from_rgb8(0x64, 0x74, 0x8b));
        assert_color_eq(p.tab_add_hover_bg, Color::from_rgba8(233, 84, 32, 0.14));
        assert_color_eq(p.tab_add_hover_border, Color::from_rgba8(233, 84, 32, 0.42));
        assert_color_eq(p.tab_add_hover_fg, Color::from_rgb8(0xe9, 0x54, 0x20));

        // Status dot & scrollbar
        assert_color_eq(p.save_dot_saved, Color::from_rgb8(0x16, 0xa3, 0x4a));
        assert_color_eq(p.save_dot_saving, Color::from_rgb8(0xf5, 0x9e, 0x0b));
        assert_color_eq(p.scrollbar_handle, Color::from_rgba8(148, 163, 184, 0.40));
        assert_color_eq(
            p.scrollbar_handle_active,
            Color::from_rgba8(233, 84, 32, 0.72),
        );
    }

    #[test]
    fn resolve_respects_theme_preference_and_system_mode() {
        assert_eq!(
            Palette::resolve(ThemePreference::Dark, false),
            Palette::dark()
        );
        assert_eq!(
            Palette::resolve(ThemePreference::Light, true),
            Palette::light()
        );
        assert_eq!(
            Palette::resolve(ThemePreference::Auto, true),
            Palette::dark()
        );
        assert_eq!(
            Palette::resolve(ThemePreference::Auto, false),
            Palette::light()
        );
    }

    #[test]
    fn widget_styles_apply_exact_radii_and_state_colors() {
        let dark = Palette::dark();

        // Pill right vs left vs dragging
        let pill_right = pill_container_style(&dark, DockEdge::Right, false, false);
        assert_eq!(
            pill_right.border.radius,
            Radius {
                top_left: 10.0,
                top_right: 0.0,
                bottom_right: 0.0,
                bottom_left: 10.0,
            }
        );
        assert_eq!(pill_right.border.width, 1.0);

        let pill_left = pill_container_style(&dark, DockEdge::Left, true, false);
        assert_eq!(
            pill_left.border.radius,
            Radius {
                top_left: 0.0,
                top_right: 10.0,
                bottom_right: 10.0,
                bottom_left: 0.0,
            }
        );
        assert_eq!(
            pill_left.background,
            Some(Background::Color(dark.pill_bg_hover))
        );

        let pill_drag = pill_container_style(&dark, DockEdge::Right, false, true);
        assert_eq!(pill_drag.border.radius, Radius::from(11.0));
        assert_eq!(pill_drag.border.width, 1.5);
        assert_color_eq(pill_drag.border.color, ACCENT_ORANGE);

        // Card & header
        let card = card_container_style(&dark);
        assert_eq!(card.border.radius, Radius::from(16.0));
        assert_eq!(card.background, Some(Background::Color(dark.card_bg)));

        let header = header_container_style(&dark);
        assert_eq!(
            header.border.radius,
            Radius {
                top_left: 15.0,
                top_right: 15.0,
                bottom_right: 0.0,
                bottom_left: 0.0,
            }
        );

        // Pinned icon button
        let pin_active = icon_button_style(&dark, true, button::Status::Active);
        assert_eq!(
            pin_active.background,
            Some(Background::Color(dark.icon_pinned_bg))
        );
        assert_color_eq(pin_active.text_color, dark.icon_pinned_fg);

        let pin_hover = icon_button_style(&dark, true, button::Status::Hovered);
        assert_eq!(
            pin_hover.background,
            Some(Background::Color(dark.icon_pinned_hover_bg))
        );
        assert_color_eq(pin_hover.text_color, dark.icon_pinned_hover_fg);

        // Close tab hover & add tab hover
        let close_hover = tab_close_button_style(&dark, button::Status::Hovered);
        assert_eq!(
            close_hover.background,
            Some(Background::Color(dark.tab_close_hover_bg))
        );
        assert_color_eq(close_hover.text_color, dark.tab_close_hover_fg);

        let add_hover = tab_add_button_style(&dark, DockEdge::Left, button::Status::Hovered);
        assert_eq!(
            add_hover.background,
            Some(Background::Color(dark.tab_add_hover_bg))
        );
        assert_color_eq(add_hover.border.color, dark.tab_add_hover_border);
        assert_color_eq(add_hover.text_color, dark.tab_add_hover_fg);

        // Editor & scrollable
        let ed = editor_style(&dark, text_editor::Status::Active);
        assert_eq!(ed.background, Background::Color(Color::TRANSPARENT));
        assert_color_eq(ed.value, dark.editor_text);

        let sc_idle = scrollable_style(
            &dark,
            scrollable::Status::Active {
                is_horizontal_scrollbar_disabled: true,
                is_vertical_scrollbar_disabled: false,
            },
        );
        assert_eq!(
            sc_idle.vertical_rail.scroller.background,
            Background::Color(dark.scrollbar_handle)
        );

        let sc_hover = scrollable_style(
            &dark,
            scrollable::Status::Hovered {
                is_horizontal_scrollbar_hovered: false,
                is_vertical_scrollbar_hovered: true,
                is_horizontal_scrollbar_disabled: true,
                is_vertical_scrollbar_disabled: false,
            },
        );
        assert_eq!(
            sc_hover.vertical_rail.scroller.background,
            Background::Color(dark.scrollbar_handle_active)
        );
    }
}
