import test from 'node:test';
import assert from 'node:assert/strict';
import {
    computeExpandedHeight,
    computePillRect,
    computeCardRect,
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

test('computePillRect hugs right edge of monitor at topOffsetPercent', () => {
    const monitor = { x: 1920, y: 0, width: 1920, height: 1080 };
    const idle = computePillRect({ monitor, topOffsetPercent: 10, hovered: false });
    assert.deepEqual(idle, { x: 3828, y: 108, width: 12, height: 64 });

    const hovered = computePillRect({ monitor, topOffsetPercent: 10, hovered: true });
    assert.deepEqual(hovered, { x: 3820, y: 108, width: 20, height: 64 });
});

test('computeCardRect stays within monitor vertical bounds with right margin', () => {
    const monitor = { x: 0, y: 0, width: 1920, height: 1080 };
    const normal = computeCardRect({
        monitor,
        topOffsetPercent: 10,
        cardWidth: 320,
        cardHeight: 240,
        rightMargin: 10,
    });
    assert.deepEqual(normal, { x: 1590, y: 108, width: 320, height: 240 });

    // Near bottom edge should clamp upward so card never overflows off-screen
    const clamped = computeCardRect({
        monitor,
        topOffsetPercent: 85,
        cardWidth: 320,
        cardHeight: 400,
        rightMargin: 10,
        bottomMargin: 24,
    });
    assert.deepEqual(clamped, { x: 1590, y: 656, width: 320, height: 400 });
});

test('isDarkColorScheme maps GNOME color-scheme & gtk-theme accurately', () => {
    assert.equal(isDarkColorScheme('prefer-dark', 'Yaru'), true);
    assert.equal(isDarkColorScheme('prefer-light', 'Yaru-dark'), false);
    assert.equal(isDarkColorScheme('default', 'Yaru-dark'), true);
    assert.equal(isDarkColorScheme('default', 'Yaru'), false);
});
