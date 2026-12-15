import { DOCK_EDGE_FRACTION, zoneAt } from "./constraints.js";
export function containsPoint(rect, x, y) {
    return x >= rect.x && x <= rect.x + rect.width && y >= rect.y && y <= rect.y + rect.height;
}
export function zoneInRect(rect, x, y, edge = DOCK_EDGE_FRACTION) {
    if (!(rect.width > 0) || !(rect.height > 0))
        return 'center';
    return zoneAt((x - rect.x) / rect.width, (y - rect.y) / rect.height, edge);
}
export function insertionIndex(tabRects, x) {
    let index = 0;
    for (const rect of tabRects) {
        if (x < rect.x + rect.width / 2)
            break;
        index += 1;
    }
    return index;
}
export const SPLIT_MINIMUMS = { divider: 0, chip: 100, body: 48 };
export function halvesFit(measure, minimums = SPLIT_MINIMUMS) {
    const { pane, strip } = measure;
    if (!(pane.width > 0) || !(pane.height > 0) || !(strip.width > 0))
        return { row: true, column: true };
    const borders = Math.max(0, pane.width - strip.width);
    const fixed = Math.max(0, strip.width - measure.chipsWidth - measure.fillWidth - (measure.splitControlWidth ?? 0));
    const halfWidth = (pane.width - minimums.divider) / 2 - borders;
    const halfHeight = (pane.height - minimums.divider) / 2 - borders;
    return {
        row: halfWidth >= fixed + minimums.chip,
        column: halfHeight >= strip.height + minimums.body,
    };
}
export const DRAG_THRESHOLD = 4;
export function passedThreshold(startX, startY, x, y) {
    return Math.abs(x - startX) >= DRAG_THRESHOLD || Math.abs(y - startY) >= DRAG_THRESHOLD;
}
export function dividerSizes(sizes, index, delta) {
    const before = sizes[index];
    const after = sizes[index + 1];
    if (before === undefined || after === undefined)
        return [...sizes];
    const next = [...sizes];
    next[index] = before + delta;
    next[index + 1] = after - delta;
    return next;
}
export function movedRect(rect, dx, dy) {
    return { ...rect, x: rect.x + dx, y: rect.y + dy };
}
export function resizedRect(rect, dx, dy, min) {
    return {
        ...rect,
        width: Math.max(min.width, rect.width + dx),
        height: Math.max(min.height, rect.height + dy),
    };
}
export const FLOAT_RESISTANCE = 120;
function clampAxis(value, min, max) {
    return Math.max(min, Math.min(value, max));
}
export function legalFloatRect(rect, bounds) {
    const width = Math.min(rect.width, bounds.width);
    const height = Math.min(rect.height, bounds.height - bounds.top);
    return {
        x: clampAxis(rect.x, 0, bounds.width - width),
        y: clampAxis(rect.y, bounds.top, bounds.height - height),
        width,
        height,
    };
}
function resist(overflow) {
    return Math.sign(overflow) * FLOAT_RESISTANCE * Math.abs(overflow) / (FLOAT_RESISTANCE + Math.abs(overflow));
}
export function resistedRect(desired, bounds) {
    const legal = legalFloatRect(desired, bounds);
    return { ...legal, x: legal.x + resist(desired.x - legal.x), y: legal.y + resist(desired.y - legal.y) };
}
const MAX_INVERTIBLE = FLOAT_RESISTANCE * 0.99;
function unresist(displacement) {
    const shown = Math.min(Math.abs(displacement), MAX_INVERTIBLE);
    return Math.sign(displacement) * FLOAT_RESISTANCE * shown / (FLOAT_RESISTANCE - shown);
}
export function unresistedRect(drawn, bounds) {
    const legal = legalFloatRect(drawn, bounds);
    return { ...legal, x: legal.x + unresist(drawn.x - legal.x), y: legal.y + unresist(drawn.y - legal.y) };
}
export function boundedResize(rect, bounds, min) {
    return {
        ...rect,
        width: Math.max(min.width, Math.min(rect.width, bounds.width - rect.x)),
        height: Math.max(min.height, Math.min(rect.height, bounds.height - rect.y)),
    };
}
export function floatRectAt(x, y, size) {
    return { x: Math.max(0, x - GRAB_OFFSET.x), y: Math.max(0, y - GRAB_OFFSET.y), ...size };
}
const GRAB_OFFSET = { x: 60, y: 14 };
