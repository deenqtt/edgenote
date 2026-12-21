/**
 * Pure layout & theme calculation helpers for EdgeNote.
 * Pure ESM (no GNOME/GI dependencies) so geometry math is unit-tested cleanly.
 */

export const PILL_WIDTH_IDLE = 12;
export const PILL_WIDTH_HOVER = 20;
export const PILL_HEIGHT = 64;

export function clamp(value, min, max) {
    return Math.min(Math.max(value, min), max);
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
        safeMin,
        Math.round(monitorHeight * (clamp(maxHeightPercent, 25, 85) / 100))
    );
    const desired = Math.ceil(Math.max(0, textNaturalHeight) + chromeHeight);
    const scrollable = desired > maxHeight;
    const height = clamp(desired, safeMin, maxHeight);
    return { height, scrollable, maxHeight };
}

/**
 * Computes geometry of the collapsed right-edge pill.
 */
export function computePillRect({
    monitor,
    topOffsetPercent = 10,
    hovered = false,
    pillHeight = PILL_HEIGHT,
}) {
    const width = hovered ? PILL_WIDTH_HOVER : PILL_WIDTH_IDLE;
    const yOffset = Math.round(monitor.height * (clamp(topOffsetPercent, 4, 80) / 100));
    const y = clamp(
        monitor.y + yOffset,
        monitor.y + 36,
        monitor.y + monitor.height - pillHeight - 16
    );
    return {
        x: monitor.x + monitor.width - width,
        y,
        width,
        height: pillHeight,
    };
}

/**
 * Computes geometry of the expanded floating rounded card, clamped so
 * it never overflows the bottom of the monitor.
 */
export function computeCardRect({
    monitor,
    topOffsetPercent = 10,
    cardWidth = 320,
    cardHeight = 180,
    rightMargin = 10,
    topMargin = 36,
    bottomMargin = 24,
}) {
    const width = clamp(Math.round(cardWidth), 240, Math.min(600, monitor.width - rightMargin * 2));
    const height = Math.round(cardHeight);
    const desiredY = monitor.y + Math.round(monitor.height * (clamp(topOffsetPercent, 4, 80) / 100));
    const minY = monitor.y + topMargin;
    const maxY = Math.max(minY, monitor.y + monitor.height - height - bottomMargin);

    return {
        x: monitor.x + monitor.width - width - rightMargin,
        y: clamp(desiredY, minY, maxY),
        width,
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
