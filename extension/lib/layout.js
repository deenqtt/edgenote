/**
 * Pure layout & theme calculation helpers for EdgeNote.
 * Pure ESM (no GNOME/GI dependencies) so geometry math is unit-tested cleanly.
 */

export const PILL_WIDTH_IDLE = 14;
export const PILL_WIDTH_HOVER = 22;
export const PILL_WIDTH_DRAG = 26;
export const PILL_HEIGHT = 64;
export const TAB_RAIL_WIDTH = 34;

export const MIN_TOP_OFFSET_PERCENT = 4;
export const MAX_TOP_OFFSET_PERCENT = 86;

export function clamp(value, min, max) {
    return Math.min(Math.max(value, min), max);
}

export function normalizeEdge(edge) {
    return edge === 'left' ? 'left' : 'right';
}

/**
 * Finds the index of the monitor containing (x, y), or falls back to
 * nearest monitor by center distance if (x, y) lies outside all rects.
 */
export function findMonitorIndexAtPoint(monitors, x, y) {
    if (!Array.isArray(monitors) || monitors.length === 0)
        return 0;

    for (let i = 0; i < monitors.length; i++) {
        const m = monitors[i];
        if (x >= m.x && x < m.x + m.width && y >= m.y && y < m.y + m.height)
            return i;
    }

    let bestIdx = 0;
    let bestDist = Infinity;
    for (let i = 0; i < monitors.length; i++) {
        const m = monitors[i];
        const cx = m.x + m.width / 2;
        const cy = m.y + m.height / 2;
        const d = Math.hypot(x - cx, y - cy);
        if (d < bestDist) {
            bestDist = d;
            bestIdx = i;
        }
    }
    return bestIdx;
}

/**
 * Computes minimum card height so vertical side tabs never overflow past
 * the bottom edge of the note card.
 */
export function computeMinCardHeight(tabCount = 1, baseMinHeight = 140) {
    const safeTabs = Math.max(1, Math.round(tabCount));
    const railHeight = 14 + 48 + Math.max(0, safeTabs - 1) * 37 + 35 + 16;
    return Math.max(Math.round(baseMinHeight), railHeight);
}

/**
 * Computes the dynamic expanded height of the floating card based on
 * text natural height, chrome overhead (header + padding), and screen bounds.
 */
export function computeExpandedHeight({
    textNaturalHeight,
    chromeHeight = 64,
    monitorHeight = 1080,
    minHeight = 140,
    maxHeightPercent = 60,
}) {
    const safeMin = Math.max(100, Math.round(minHeight));
    const maxHeight = Math.max(
        140,
        Math.round(monitorHeight * (clamp(maxHeightPercent, 25, 85) / 100))
    );
    const effectiveMin = Math.min(safeMin, maxHeight);
    const desired = Math.ceil(Math.max(0, textNaturalHeight) + chromeHeight);
    const scrollable = desired > maxHeight;
    const height = clamp(desired, effectiveMin, maxHeight);
    return { height, scrollable, maxHeight };
}

/**
 * Computes geometry of the collapsed edge pill on either the right or left edge.
 */
export function computePillRect({
    monitor,
    topOffsetPercent = 10,
    hovered = false,
    pillHeight = PILL_HEIGHT,
    edge = 'right',
}) {
    const side = normalizeEdge(edge);
    const width = hovered ? PILL_WIDTH_HOVER : PILL_WIDTH_IDLE;
    const pct = clamp(topOffsetPercent, MIN_TOP_OFFSET_PERCENT, MAX_TOP_OFFSET_PERCENT);
    const yOffset = Math.round(monitor.height * (pct / 100));
    const y = clamp(
        monitor.y + yOffset,
        monitor.y + 36,
        monitor.y + monitor.height - pillHeight - 24
    );
    const x = side === 'left'
        ? monitor.x
        : monitor.x + monitor.width - width;
    return {
        x,
        y,
        width,
        height: pillHeight,
    };
}

/**
 * Computes snapped edge ('left' | 'right') and persisted topOffsetPercent
 * when the user finishes dragging the collapsed pill.
 */
export function computeSnapFromDrag({
    monitor,
    pointerX,
    pointerY,
    pillHeight = PILL_HEIGHT,
}) {
    const midX = monitor.x + monitor.width / 2;
    const edge = pointerX < midX ? 'left' : 'right';

    const topY = clamp(
        pointerY - pillHeight / 2,
        monitor.y + 36,
        monitor.y + monitor.height - pillHeight - 24
    );
    const rawPercent = ((topY - monitor.y) / Math.max(1, monitor.height)) * 100;
    const topOffsetPercent = clamp(
        Math.round(rawPercent),
        MIN_TOP_OFFSET_PERCENT,
        MAX_TOP_OFFSET_PERCENT
    );

    return { edge, topOffsetPercent };
}

/**
 * Computes geometry of the expanded floating container (card + optional outer tab rail),
 * clamped so it never overflows the monitor bounds.
 */
export function computeCardRect({
    monitor,
    topOffsetPercent = 10,
    cardWidth = 320,
    cardHeight = 180,
    rightMargin = 10,
    edgeMargin = null,
    topMargin = 36,
    bottomMargin = 24,
    edge = 'right',
    tabRailWidth = 0,
}) {
    const side = normalizeEdge(edge);
    const margin = edgeMargin !== null ? edgeMargin : rightMargin;
    const rail = Math.max(0, Math.round(tabRailWidth));
    const clampedCardWidth = clamp(
        Math.round(cardWidth),
        240,
        Math.min(600, monitor.width - margin * 2 - rail)
    );
    const totalWidth = clampedCardWidth + rail;
    const height = Math.round(cardHeight);
    const pct = clamp(topOffsetPercent, MIN_TOP_OFFSET_PERCENT, MAX_TOP_OFFSET_PERCENT);
    const desiredY = monitor.y + Math.round(monitor.height * (pct / 100));
    const minY = monitor.y + topMargin;
    const maxY = Math.max(minY, monitor.y + monitor.height - height - bottomMargin);

    const x = side === 'left'
        ? monitor.x + margin
        : monitor.x + monitor.width - totalWidth - margin;

    return {
        x,
        y: clamp(desiredY, minY, maxY),
        width: totalWidth,
        cardWidth: clampedCardWidth,
        height,
    };
}

/**
 * Determines whether dark theme should be active from GNOME interface settings.
 */
export function isDarkColorScheme(colorScheme = 'default', gtkTheme = '') {
    if (colorScheme === 'prefer-dark')
        return true;
    if (colorScheme === 'prefer-light')
        return false;
    return String(gtkTheme).toLowerCase().includes('dark');
}
