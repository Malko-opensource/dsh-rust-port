import { assertNever, dockPaneIds } from "./tree.js";
export const MAX_DOCK_PANES = 4;
export const MIN_PANE_FRACTION = 0.12;
export const FLOAT_DEFAULT_SIZE = { width: 380, height: 300 };
export const FLOAT_MIN_SIZE = { width: 220, height: 140 };
export const DOCK_EDGE_FRACTION = 0.25;
export function dockPaneCount(state) {
    return dockPaneIds(state).length;
}
export function canSplit(state) {
    return dockPaneCount(state) < MAX_DOCK_PANES;
}
export const DOCK_ZONES = ['center', 'top', 'right', 'bottom', 'left'];
export function zoneAt(x, y, edge = DOCK_EDGE_FRACTION) {
    let zone = 'left';
    let distance = x;
    if (1 - x < distance) {
        zone = 'right';
        distance = 1 - x;
    }
    if (y < distance) {
        zone = 'top';
        distance = y;
    }
    if (1 - y < distance) {
        zone = 'bottom';
        distance = 1 - y;
    }
    return distance < edge ? zone : 'center';
}
export function zoneSplit(zone) {
    switch (zone) {
        case 'center': return undefined;
        case 'left': return { axis: 'row', direction: 'before' };
        case 'right': return { axis: 'row', direction: 'after' };
        case 'top': return { axis: 'column', direction: 'before' };
        case 'bottom': return { axis: 'column', direction: 'after' };
        default: return assertNever(zone, 'layout: dock zone');
    }
}
export function clampSizes(sizes, minimum = MIN_PANE_FRACTION) {
    if (sizes.length === 0)
        return [];
    const floor = Math.min(minimum, 1 / sizes.length);
    const positive = sizes.map(size => (size > 0 ? size : 0));
    const total = positive.reduce((sum, size) => sum + size, 0);
    let shares = total > 0 ? positive.map(size => size / total) : positive.map(() => 1 / sizes.length);
    const pinned = new Set();
    for (;;) {
        const under = shares.flatMap((share, index) => (!pinned.has(index) && share < floor ? [index] : []));
        if (under.length === 0)
            return shares;
        for (const index of under)
            pinned.add(index);
        const remainder = 1 - pinned.size * floor;
        const freeTotal = shares.reduce((sum, share, index) => (pinned.has(index) ? sum : sum + share), 0);
        shares = shares.map((share, index) => (pinned.has(index) ? floor : (share / freeTotal) * remainder));
    }
}
