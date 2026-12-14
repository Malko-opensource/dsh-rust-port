import css from "../ported/packages/client/ui-sidebar-documentpreview/src/client/zoom/ZoomViewport.module.css";
export const PINCH_SETTLE_DELAY_MS = 120;
export const CONTROLS_HIDE_DELAY_MS = 420;
export const CONTROLS_REVEAL_HEIGHT_PX = 72;
export function pointerAnchor(clientX, clientY) {
    const lookup = Reflect.get(document, 'elementFromPoint');
    if (typeof lookup !== 'function')
        return undefined;
    const hit = Reflect.apply(lookup, document, [clientX, clientY]);
    const surface = hit?.closest('[data-document-zoom-surface]');
    if (surface == null)
        return undefined;
    const bounds = surface.getBoundingClientRect();
    return { surface, x: clientX - bounds.left, y: clientY - bounds.top, clientX, clientY };
}
export function fitWidthZoom(viewportWidth, intrinsicWidth, horizontalInset = 0) {
    if (intrinsicWidth === undefined || intrinsicWidth <= 0)
        return 1;
    return Math.min(1, Math.max(1, viewportWidth - horizontalInset) / intrinsicWidth);
}
export const zoomSurfaceClass = css.surface;
