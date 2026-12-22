import test from 'node:test';
import assert from 'node:assert/strict';
import {
    PILL_WIDTH_IDLE,
    PILL_WIDTH_HOVER,
    TAB_RAIL_WIDTH,
    computeExpandedHeight,
    computeMinCardHeight,
    computePillRect,
    computeCardRect,
    computeSnapFromDrag,
    findMonitorIndexAtPoint,
    isDarkColorScheme,
    clamp,
} from '../extension/lib/layout.js';

test('clamp restricts value to [min, max]', () => {
    assert.equal(clamp(5, 10, 20), 10);
    assert.equal(clamp(25, 10, 20), 20);
    assert.equal(clamp(15, 10, 20), 15);
});

test('computeExpandedHeight enforces min height for short content', () => {
    const result = computeExpandedHeight({
        textNaturalHeight: 24,
        chromeHeight: 64,
        monitorHeight: 1080,
        minHeight: 140,
        maxHeightPercent: 60,
    });
    assert.equal(result.height, 140);
    assert.equal(result.scrollable, false);
});

test('computeExpandedHeight grows dynamically for medium content', () => {
    const result = computeExpandedHeight({
        textNaturalHeight: 210,
        chromeHeight: 64,
        monitorHeight: 1080,
        minHeight: 140,
        maxHeightPercent: 60,
    });
    assert.equal(result.height, 274);
    assert.equal(result.scrollable, false);
});

test('computeExpandedHeight caps at maxHeightPercent and flags scrollable', () => {
    const result = computeExpandedHeight({
        textNaturalHeight: 900,
        chromeHeight: 64,
        monitorHeight: 1000,
        minHeight: 140,
        maxHeightPercent: 60,
    });
    assert.equal(result.height, 600);
    assert.equal(result.scrollable, true);
});

test('computeMinCardHeight scales up when multiple tabs exist', () => {
    assert.equal(computeMinCardHeight(1, 140), 140);
    assert.ok(computeMinCardHeight(5, 140) > 220);
});

test('computePillRect hugs right or left edge of monitor at topOffsetPercent', () => {
    const monitor = { x: 1920, y: 0, width: 1920, height: 1080 };
    const rightIdle = computePillRect({ monitor, topOffsetPercent: 10, hovered: false, edge: 'right' });
    assert.deepEqual(rightIdle, { x: 3840 - PILL_WIDTH_IDLE, y: 108, width: PILL_WIDTH_IDLE, height: 64 });

    const rightHover = computePillRect({ monitor, topOffsetPercent: 10, hovered: true, edge: 'right' });
    assert.deepEqual(rightHover, { x: 3840 - PILL_WIDTH_HOVER, y: 108, width: PILL_WIDTH_HOVER, height: 64 });

    const leftIdle = computePillRect({ monitor, topOffsetPercent: 50, hovered: false, edge: 'left' });
    assert.deepEqual(leftIdle, { x: 1920, y: 540, width: PILL_WIDTH_IDLE, height: 64 });

    const leftHover = computePillRect({ monitor, topOffsetPercent: 50, hovered: true, edge: 'left' });
    assert.deepEqual(leftHover, { x: 1920, y: 540, width: PILL_WIDTH_HOVER, height: 64 });
});

test('computeSnapFromDrag snaps to nearest horizontal edge and clamps vertical percent', () => {
    const monitor = { x: 0, y: 0, width: 1920, height: 1080 };

    const leftSnap = computeSnapFromDrag({ monitor, pointerX: 200, pointerY: 540 });
    assert.equal(leftSnap.edge, 'left');
    assert.equal(leftSnap.topOffsetPercent, 47);

    const rightBottomSnap = computeSnapFromDrag({ monitor, pointerX: 1700, pointerY: 1050 });
    assert.equal(rightBottomSnap.edge, 'right');
    assert.equal(rightBottomSnap.topOffsetPercent, 86);
});

test('findMonitorIndexAtPoint locates correct monitor in dual-monitor setup', () => {
    const monitors = [
        { x: 0, y: 0, width: 1920, height: 1080 },
        { x: 1920, y: 0, width: 1920, height: 1080 },
    ];
    assert.equal(findMonitorIndexAtPoint(monitors, 100, 400), 0);
    assert.equal(findMonitorIndexAtPoint(monitors, 2100, 400), 1);
    assert.equal(findMonitorIndexAtPoint(monitors, 3830, 500), 1);
});

test('computeCardRect supports left/right edge and outer tabRailWidth', () => {
    const monitor = { x: 0, y: 0, width: 1920, height: 1080 };
    const rightCard = computeCardRect({
        monitor,
        topOffsetPercent: 10,
        cardWidth: 320,
        cardHeight: 240,
        edgeMargin: 10,
        edge: 'right',
        tabRailWidth: TAB_RAIL_WIDTH,
    });
    assert.deepEqual(rightCard, {
        x: 1920 - (320 + TAB_RAIL_WIDTH) - 10,
        y: 108,
        width: 320 + TAB_RAIL_WIDTH,
        cardWidth: 320,
        height: 240,
    });

    const leftCard = computeCardRect({
        monitor,
        topOffsetPercent: 85,
        cardWidth: 320,
        cardHeight: 400,
        edgeMargin: 10,
        bottomMargin: 24,
        edge: 'left',
        tabRailWidth: TAB_RAIL_WIDTH,
    });
    assert.deepEqual(leftCard, {
        x: 10,
        y: 656,
        width: 320 + TAB_RAIL_WIDTH,
        cardWidth: 320,
        height: 400,
    });
});

test('isDarkColorScheme maps GNOME color-scheme & gtk-theme accurately', () => {
    assert.equal(isDarkColorScheme('prefer-dark', 'Yaru'), true);
    assert.equal(isDarkColorScheme('prefer-light', 'Yaru-dark'), false);
    assert.equal(isDarkColorScheme('default', 'Yaru-dark'), true);
    assert.equal(isDarkColorScheme('default', 'Yaru'), false);
});
