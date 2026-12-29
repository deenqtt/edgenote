//! Pure multi-monitor pill/card geometry matching `extension/lib/layout.js`.

use serde::{Deserialize, Serialize};

/// Width of the collapsed edge pill at rest (in logical pixels).
pub const PILL_WIDTH_IDLE: i32 = 14;
/// Width of the collapsed edge pill while hovered (in logical pixels).
pub const PILL_WIDTH_HOVER: i32 = 22;
/// Width of the collapsed edge pill while dragged (in logical pixels).
pub const PILL_WIDTH_DRAG: i32 = 26;
/// Height of the collapsed edge pill (in logical pixels).
pub const PILL_HEIGHT: i32 = 64;
/// Width of the outer vertical tab rail when multiple notes exist (in logical pixels).
pub const TAB_RAIL_WIDTH: i32 = 34;

/// Minimum allowed vertical offset percentage from the top of the monitor.
pub const MIN_TOP_OFFSET_PERCENT: i32 = 4;
/// Maximum allowed vertical offset percentage from the top of the monitor.
pub const MAX_TOP_OFFSET_PERCENT: i32 = 86;

/// Outer transparent window width allocated for the collapsed pill (accommodates hover/drag width).
pub const PILL_WINDOW_WIDTH: i32 = 28;
/// Outer transparent window height allocated for the collapsed pill (accommodates shadow/padding).
pub const PILL_WINDOW_HEIGHT: i32 = 76;

const PILL_TOP_MARGIN: i32 = 36;
const PILL_BOTTOM_MARGIN: i32 = 24;
const CARD_EDGE_MARGIN: i32 = 10;
const CARD_TOP_MARGIN: i32 = 36;
const CARD_BOTTOM_MARGIN: i32 = 24;

/// Screen edge where the collapsed pill and expanded card are docked.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DockEdge {
    Left,
    #[default]
    Right,
}

/// Logical display bounds of a monitor in virtual desktop coordinates.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MonitorRect {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

/// Screen-space rectangle for a pill or card window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

/// Result of dynamic card height calculation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExpandedHeight {
    pub height: i32,
    pub scrollable: bool,
    pub max_height: i32,
}

/// Result of snapping a pill drag gesture to the nearest horizontal edge and vertical offset.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SnapResult {
    pub edge: DockEdge,
    pub top_offset_percent: i32,
}

/// Returns the index of the monitor containing `(x, y)`, or the nearest monitor by center distance.
/// Returns `0` when `monitors` is empty.
pub fn find_monitor_index_at_point(monitors: &[MonitorRect], x: i32, y: i32) -> usize {
    if monitors.is_empty() {
        return 0;
    }

    let px = i64::from(x);
    let py = i64::from(y);

    for (i, m) in monitors.iter().enumerate() {
        let mx = i64::from(m.x);
        let my = i64::from(m.y);
        let mw = i64::from(m.width);
        let mh = i64::from(m.height);
        if px >= mx && px < mx + mw && py >= my && py < my + mh {
            return i;
        }
    }

    let mut best_idx = 0;
    let mut best_dist = f64::INFINITY;
    for (i, m) in monitors.iter().enumerate() {
        let cx = f64::from(m.x) + f64::from(m.width) / 2.0;
        let cy = f64::from(m.y) + f64::from(m.height) / 2.0;
        let dist = (f64::from(x) - cx).hypot(f64::from(y) - cy);
        if dist < best_dist {
            best_dist = dist;
            best_idx = i;
        }
    }
    best_idx
}

/// Computes minimum card height so vertical side tabs never overflow past the bottom of the card.
pub fn compute_min_card_height(tab_count: usize, base_min_height: i32) -> i32 {
    let safe_tabs = tab_count.max(1).min(i32::MAX as usize) as i32;
    let rail_height = 113_i32.saturating_add((safe_tabs - 1).saturating_mul(37));
    base_min_height.max(rail_height)
}

/// Computes dynamic expanded card height from natural text height, chrome overhead, and monitor bounds.
pub fn compute_expanded_height(
    text_natural_height: f32,
    chrome_height: i32,
    monitor_height: i32,
    min_height: i32,
    max_height_percent: i32,
) -> ExpandedHeight {
    let safe_min = min_height.max(100);
    let pct = max_height_percent.clamp(25, 85);
    let raw_max = (f64::from(monitor_height.max(0)) * (f64::from(pct) / 100.0)).round() as i32;
    let max_height = raw_max.max(140);
    let effective_min = safe_min.min(max_height);

    let safe_text = if text_natural_height.is_finite() {
        f64::from(text_natural_height.max(0.0))
    } else {
        0.0
    };
    let desired = (safe_text + f64::from(chrome_height)).ceil() as i32;
    let scrollable = desired > max_height;
    let height = desired.clamp(effective_min, max_height);

    ExpandedHeight {
        height,
        scrollable,
        max_height,
    }
}

/// Computes the collapsed edge pill rectangle on the specified monitor and dock edge.
pub fn compute_pill_rect(
    monitor: MonitorRect,
    top_offset_percent: i32,
    hovered: bool,
    edge: DockEdge,
) -> Rect {
    let width = if hovered {
        PILL_WIDTH_HOVER
    } else {
        PILL_WIDTH_IDLE
    };
    let pct = top_offset_percent.clamp(MIN_TOP_OFFSET_PERCENT, MAX_TOP_OFFSET_PERCENT);
    let y_offset = (f64::from(monitor.height) * (f64::from(pct) / 100.0)).round() as i32;

    let min_y = monitor.y + PILL_TOP_MARGIN;
    let max_y = (monitor.y + monitor.height - PILL_HEIGHT - PILL_BOTTOM_MARGIN).max(min_y);
    let y = (monitor.y + y_offset).clamp(min_y, max_y);

    let x = match edge {
        DockEdge::Left => monitor.x,
        DockEdge::Right => monitor.x + monitor.width - width,
    };

    Rect {
        x,
        y,
        width,
        height: PILL_HEIGHT,
    }
}

/// Computes snapped edge and clamped vertical offset percentage after dragging the pill.
pub fn compute_snap_from_drag(monitor: MonitorRect, pointer_x: i32, pointer_y: i32) -> SnapResult {
    let mid_x = f64::from(monitor.x) + f64::from(monitor.width) / 2.0;
    let edge = if f64::from(pointer_x) < mid_x {
        DockEdge::Left
    } else {
        DockEdge::Right
    };

    let min_y = f64::from(monitor.y + PILL_TOP_MARGIN);
    let max_y = f64::from(monitor.y + monitor.height - PILL_HEIGHT - PILL_BOTTOM_MARGIN).max(min_y);
    let top_y = (f64::from(pointer_y) - f64::from(PILL_HEIGHT) / 2.0).clamp(min_y, max_y);

    let raw_percent = ((top_y - f64::from(monitor.y)) / f64::from(monitor.height.max(1))) * 100.0;
    let top_offset_percent =
        (raw_percent.round() as i32).clamp(MIN_TOP_OFFSET_PERCENT, MAX_TOP_OFFSET_PERCENT);

    SnapResult {
        edge,
        top_offset_percent,
    }
}

/// Computes the expanded container rectangle (card + outer tab rail), clamped inside monitor bounds.
pub fn compute_card_rect(
    monitor: MonitorRect,
    top_offset_percent: i32,
    card_width: i32,
    card_height: i32,
    edge: DockEdge,
    tab_rail_width: i32,
) -> Rect {
    let rail = tab_rail_width.max(0);
    let max_card_width = 600
        .min(monitor.width - CARD_EDGE_MARGIN * 2 - rail)
        .max(240);
    let clamped_card_width = card_width.clamp(240, max_card_width);
    let total_width = clamped_card_width + rail;
    let height = card_height.max(0);

    let pct = top_offset_percent.clamp(MIN_TOP_OFFSET_PERCENT, MAX_TOP_OFFSET_PERCENT);
    let desired_y =
        monitor.y + (f64::from(monitor.height) * (f64::from(pct) / 100.0)).round() as i32;
    let min_y = monitor.y + CARD_TOP_MARGIN;
    let max_y = (monitor.y + monitor.height - height - CARD_BOTTOM_MARGIN).max(min_y);
    let y = desired_y.clamp(min_y, max_y);

    let x = match edge {
        DockEdge::Left => monitor.x + CARD_EDGE_MARGIN,
        DockEdge::Right => monitor.x + monitor.width - total_width - CARD_EDGE_MARGIN,
    };

    Rect {
        x,
        y,
        width: total_width,
        height,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expanded_height_enforces_min_for_short_content() {
        let res = compute_expanded_height(24.0, 64, 1080, 140, 60);
        assert_eq!(
            res,
            ExpandedHeight {
                height: 140,
                scrollable: false,
                max_height: 648,
            }
        );
    }

    #[test]
    fn expanded_height_grows_dynamically_for_medium_content() {
        let res = compute_expanded_height(210.0, 64, 1080, 140, 60);
        assert_eq!(
            res,
            ExpandedHeight {
                height: 274,
                scrollable: false,
                max_height: 648,
            }
        );
    }

    #[test]
    fn expanded_height_caps_at_max_percent_and_flags_scrollable() {
        let res = compute_expanded_height(900.0, 64, 1000, 140, 60);
        assert_eq!(
            res,
            ExpandedHeight {
                height: 600,
                scrollable: true,
                max_height: 600,
            }
        );
    }

    #[test]
    fn expanded_height_handles_non_finite_and_clamped_percent() {
        let nan_res = compute_expanded_height(f32::NAN, 64, 1000, 80, 10);
        // min_height clamped to >= 100, max_height_percent clamped to >= 25% (= 250)
        assert_eq!(nan_res.height, 100);
        assert_eq!(nan_res.max_height, 250);
        assert!(!nan_res.scrollable);

        let neg_res = compute_expanded_height(-50.0, 64, 1000, 140, 95);
        // max_height_percent clamped to <= 85% (= 850)
        assert_eq!(neg_res.height, 140);
        assert_eq!(neg_res.max_height, 850);
        assert!(!neg_res.scrollable);
    }

    #[test]
    fn min_card_height_scales_with_tab_count() {
        assert_eq!(compute_min_card_height(0, 140), 140);
        assert_eq!(compute_min_card_height(1, 140), 140);
        assert_eq!(compute_min_card_height(5, 140), 261);
        assert!(compute_min_card_height(5, 140) > 220);
        assert_eq!(compute_min_card_height(usize::MAX, 140), i32::MAX);
    }

    #[test]
    fn pill_rect_hugs_right_or_left_edge_at_top_offset_percent() {
        let monitor = MonitorRect {
            x: 1920,
            y: 0,
            width: 1920,
            height: 1080,
        };

        assert_eq!(
            compute_pill_rect(monitor, 10, false, DockEdge::Right),
            Rect {
                x: 3840 - PILL_WIDTH_IDLE,
                y: 108,
                width: PILL_WIDTH_IDLE,
                height: PILL_HEIGHT,
            }
        );
        assert_eq!(
            compute_pill_rect(monitor, 10, true, DockEdge::Right),
            Rect {
                x: 3840 - PILL_WIDTH_HOVER,
                y: 108,
                width: PILL_WIDTH_HOVER,
                height: PILL_HEIGHT,
            }
        );
        assert_eq!(
            compute_pill_rect(monitor, 50, false, DockEdge::Left),
            Rect {
                x: 1920,
                y: 540,
                width: PILL_WIDTH_IDLE,
                height: PILL_HEIGHT,
            }
        );
        assert_eq!(
            compute_pill_rect(monitor, 50, true, DockEdge::Left),
            Rect {
                x: 1920,
                y: 540,
                width: PILL_WIDTH_HOVER,
                height: PILL_HEIGHT,
            }
        );
    }

    #[test]
    fn pill_rect_clamps_vertical_margins_and_survives_tiny_monitor() {
        let normal = MonitorRect {
            x: 0,
            y: 0,
            width: 1920,
            height: 1080,
        };
        // 4% of 1080 = 43, above top margin 36; 1% clamps to 4% -> 43
        assert_eq!(compute_pill_rect(normal, 1, false, DockEdge::Right).y, 43);
        // On shorter 600px monitor: 4% = 24 -> clamped to top margin 36
        let short = MonitorRect {
            x: 0,
            y: 0,
            width: 800,
            height: 600,
        };
        assert_eq!(compute_pill_rect(short, 4, false, DockEdge::Right).y, 36);
        assert_eq!(
            compute_pill_rect(short, 99, false, DockEdge::Right).y,
            600 - PILL_HEIGHT - 24
        );

        let tiny = MonitorRect {
            x: 0,
            y: 0,
            width: 100,
            height: 50,
        };
        assert_eq!(compute_pill_rect(tiny, 50, false, DockEdge::Left).y, 36);
    }

    #[test]
    fn snap_from_drag_snaps_to_nearest_edge_and_clamps_percent() {
        let monitor = MonitorRect {
            x: 0,
            y: 0,
            width: 1920,
            height: 1080,
        };

        assert_eq!(
            compute_snap_from_drag(monitor, 200, 540),
            SnapResult {
                edge: DockEdge::Left,
                top_offset_percent: 47,
            }
        );
        assert_eq!(
            compute_snap_from_drag(monitor, 1700, 1050),
            SnapResult {
                edge: DockEdge::Right,
                top_offset_percent: 86,
            }
        );
        // Exactly at horizontal midpoint snaps right (pointer_x < mid_x is Left)
        assert_eq!(
            compute_snap_from_drag(monitor, 960, 0),
            SnapResult {
                edge: DockEdge::Right,
                top_offset_percent: 4,
            }
        );
    }

    #[test]
    fn find_monitor_index_locates_monitor_and_falls_back_to_nearest() {
        assert_eq!(find_monitor_index_at_point(&[], 100, 100), 0);

        let monitors = [
            MonitorRect {
                x: 0,
                y: 0,
                width: 1920,
                height: 1080,
            },
            MonitorRect {
                x: 1920,
                y: 0,
                width: 1920,
                height: 1080,
            },
        ];
        assert_eq!(find_monitor_index_at_point(&monitors, 100, 400), 0);
        assert_eq!(find_monitor_index_at_point(&monitors, 2100, 400), 1);
        assert_eq!(find_monitor_index_at_point(&monitors, 3830, 500), 1);
        // Outside all rects, nearer to second monitor center (2880, 540)
        assert_eq!(find_monitor_index_at_point(&monitors, 4000, 500), 1);
        // Outside to the left, nearer to first monitor center (960, 540)
        assert_eq!(find_monitor_index_at_point(&monitors, -200, 500), 0);
    }

    #[test]
    fn card_rect_supports_left_right_edge_and_outer_tab_rail() {
        let monitor = MonitorRect {
            x: 0,
            y: 0,
            width: 1920,
            height: 1080,
        };

        assert_eq!(
            compute_card_rect(monitor, 10, 320, 240, DockEdge::Right, TAB_RAIL_WIDTH),
            Rect {
                x: 1920 - (320 + TAB_RAIL_WIDTH) - 10,
                y: 108,
                width: 320 + TAB_RAIL_WIDTH,
                height: 240,
            }
        );

        assert_eq!(
            compute_card_rect(monitor, 85, 320, 400, DockEdge::Left, TAB_RAIL_WIDTH),
            Rect {
                x: 10,
                y: 656,
                width: 320 + TAB_RAIL_WIDTH,
                height: 400,
            }
        );
    }

    #[test]
    fn card_rect_clamps_card_width_to_monitor_and_bounds() {
        let narrow = MonitorRect {
            x: -1000,
            y: 50,
            width: 400,
            height: 700,
        };
        // Max card width = min(600, 400 - 20 - 34) = 346
        let rect = compute_card_rect(narrow, 10, 560, 200, DockEdge::Right, TAB_RAIL_WIDTH);
        assert_eq!(rect.width, 346 + TAB_RAIL_WIDTH);
        assert_eq!(rect.x, -1000 + 400 - rect.width - 10);
        // 10% of 700 = 70 -> y = 50 + 70 = 120 (>= 50 + 36)
        assert_eq!(rect.y, 120);
    }
}
