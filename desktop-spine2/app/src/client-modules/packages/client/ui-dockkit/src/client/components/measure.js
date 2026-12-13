import { halvesFit, SPLIT_MINIMUMS } from "../engine/geometry.js";
const NO_RECT = { x: 0, y: 0, width: 0, height: 0 };
const UNMEASURED = { row: true, column: true };
function rectOf(element) {
    return element === null ? NO_RECT : element.getBoundingClientRect();
}
function px(value) {
    const parsed = Number.parseFloat(value);
    return Number.isFinite(parsed) ? parsed : 0;
}
export function paneElements(root) {
    const panes = [];
    for (const pane of root.querySelectorAll('[data-dockkit-pane]')) {
        const paneId = pane.dataset.dockkitPane;
        if (paneId === undefined)
            continue;
        panes.push([paneId, pane]);
    }
    return panes;
}
function chipMinimum(root) {
    const chip = root.querySelector('[data-dockkit-tab]');
    if (chip === null)
        return SPLIT_MINIMUMS.chip;
    const style = getComputedStyle(chip);
    const min = px(style.minWidth);
    if (min <= 0)
        return SPLIT_MINIMUMS.chip;
    if (style.boxSizing === 'border-box')
        return min;
    return min + px(style.paddingLeft) + px(style.paddingRight) + px(style.borderLeftWidth) + px(style.borderRightWidth);
}
function dividerSize(root) {
    const divider = root.querySelector('[data-dockkit-divider]');
    if (divider === null)
        return SPLIT_MINIMUMS.divider;
    const { width, height } = divider.getBoundingClientRect();
    const thickness = Math.min(width, height);
    return thickness > 0 ? thickness : SPLIT_MINIMUMS.divider;
}
function splitControlFootprint(pane) {
    const control = pane.querySelector('[data-dockkit-split-button]');
    if (control === null)
        return 0;
    const width = control.getBoundingClientRect().width;
    if (!(width > 0))
        return 0;
    const strip = pane.querySelector('[data-dockkit-strip]');
    return width + (strip === null ? 0 : px(getComputedStyle(strip).columnGap));
}
export function measurePaneFits(root, splitHiddenWhenBlocked = false) {
    const minimums = { divider: dividerSize(root), chip: chipMinimum(root), body: SPLIT_MINIMUMS.body };
    const fits = new Map();
    for (const [paneId, pane] of paneElements(root)) {
        fits.set(paneId, halvesFit({
            pane: rectOf(pane),
            strip: rectOf(pane.querySelector('[data-dockkit-strip]')),
            chipsWidth: rectOf(pane.querySelector('[data-dockkit-strip-tabs]')).width,
            fillWidth: rectOf(pane.querySelector('[data-dockkit-strip-fill]')).width,
            splitControlWidth: splitHiddenWhenBlocked ? splitControlFootprint(pane) : 0,
        }, minimums));
    }
    return fits;
}
export function fitOf(fits, paneId) {
    return fits.get(paneId) ?? UNMEASURED;
}
export function sameFits(a, b) {
    if (a.size !== b.size)
        return false;
    for (const [paneId, fit] of a) {
        const other = b.get(paneId);
        if (other === undefined || other.row !== fit.row || other.column !== fit.column)
            return false;
    }
    return true;
}
