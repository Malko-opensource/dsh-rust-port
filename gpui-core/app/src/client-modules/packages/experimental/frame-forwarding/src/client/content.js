const MAX_CONTENT_COORDINATE = 2 ** 24;
function coordinate(value) {
    return Number.isFinite(value) && Math.abs(value) <= MAX_CONTENT_COORDINATE;
}
export function validateView(view) {
    if (!coordinate(view.x) || !coordinate(view.y) || !Number.isFinite(view.scale) || view.scale <= 0 || view.scale > 64) {
        throw new TypeError('Frame content view requires coordinates within ±2^24 and scale in (0, 64].');
    }
}
export function validateWindow(window) {
    if (!coordinate(window.x) || !coordinate(window.y) || !coordinate(window.width) || !coordinate(window.height)
        || window.width <= 0 || window.height <= 0) {
        throw new TypeError('Frame content window requires coordinates within ±2^24 and extents in (0, 2^24].');
    }
}
export function contentFrame(window, view) {
    return { x: (window.x - view.x) * view.scale, y: (window.y - view.y) * view.scale,
        width: window.width * view.scale, height: window.height * view.scale };
}
