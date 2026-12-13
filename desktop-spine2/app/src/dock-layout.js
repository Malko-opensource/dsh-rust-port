function chipToFocus(key, tabs, tabId) {
    const count = tabs.length;
    const index = tabs.indexOf(tabId);
    switch (key) {
        case 'ArrowLeft': return tabs[(index - 1 + count) % count];
        case 'ArrowRight': return tabs[(index + 1) % count];
        case 'Home': return tabs[0];
        case 'End': return tabs.at(-1);
        default: return undefined;
    }
}
function selects(key) {
    return key === 'Enter' || key === ' ';
}
function hiddenSides(box) {
    // Sub-pixel scroll positions: a side counts as hidden past one whole pixel.
    const start = box.scrollLeft > 1;
    const end = box.scrollLeft + box.clientWidth < box.scrollWidth - 1;
    if (start && end)
        return 'start end';
    if (start)
        return 'start';
    if (end)
        return 'end';
    return undefined;
}
function jumpTo(element, left) {
    element.style.scrollBehavior = 'auto';
    element.scrollLeft = left;
    element.style.removeProperty('scroll-behavior');
}
const STRIP_FADE = 24;
export function observeStrip(box) {
    const element = box.current;
    /* v8 ignore next -- the box is rendered unconditionally with the strip. */
    if (element === null)
        return undefined;
    const apply = () => {
        const sides = hiddenSides(element);
        if (sides === undefined)
            delete element.dataset.dockkitStripScroll;
        else
            element.dataset.dockkitStripScroll = sides;
    };
    apply();
    element.addEventListener('scroll', apply, { passive: true });
    const observer = typeof ResizeObserver === 'undefined' ? undefined : new ResizeObserver(apply);
    observer?.observe(element);
    return () => {
        element.removeEventListener('scroll', apply);
        observer?.disconnect();
    };
}
export function keepStripOffset(box, paneId, offsets) {
    if (offsets === undefined)
        return undefined;
    const element = box.current;
    /* v8 ignore next -- the box is rendered unconditionally with the strip. */
    if (element === null)
        return undefined;
    // Layout cleanup runs before React detaches the box, so it still reads the live offset.
    return () => { offsets.set(paneId, element.scrollLeft); };
}
export function alignStrip(box, paneId, activeTabId, offsets, placed, chips) {
    const element = box.current;
    const chip = activeTabId === undefined ? undefined : chips.get(activeTabId);
    /* v8 ignore next -- the box and the active tab's chip are rendered with the strip. */
    if (element === null || chip === undefined)
        return;
    const first = placed.current !== paneId;
    placed.current = paneId;
    const recorded = first ? offsets?.get(paneId) : undefined;
    if (recorded !== undefined)
        jumpTo(element, recorded);
    const bounds = element.getBoundingClientRect();
    const rect = chip.getBoundingClientRect();
    let delta = 0;
    if (rect.left < bounds.left)
        delta = rect.left - bounds.left - STRIP_FADE;
    else if (rect.right > bounds.right)
        delta = rect.right - bounds.right + STRIP_FADE;
    if (delta === 0)
        return;
    if (first && recorded === undefined)
        jumpTo(element, element.scrollLeft + delta);
    else
        element.scrollLeft += delta;
}
export function chipHandlers(state, pane, callbacks, chips) {
    const activate = (tabId) => {
        if (state.activePaneId === pane.id && pane.activeTabId === tabId)
            return;
        callbacks.onFocusTab(tabId);
    };
    const focusChip = (tabId) => {
        const chip = chips.get(tabId);
        /* v8 ignore next -- every tab in the strip has a mounted chip, registered by its ref. */
        if (chip === undefined)
            return;
        chip.focus();
    };
    return { activate, key: tabId => (event) => {
            if (event.target !== event.currentTarget)
                return;
            if (event.altKey || event.ctrlKey || event.metaKey || event.shiftKey || event.isComposing)
                return;
            const next = chipToFocus(event.key, pane.tabs, tabId);
            if (next !== undefined) {
                event.preventDefault();
                focusChip(next);
                return;
            }
            if (selects(event.key)) {
                event.preventDefault();
                activate(tabId);
            }
        } };
}
import { getNode, getPane, findTabPane, floatRect } from './client-modules/packages/client/ui-dockkit/src/client/engine/tree.js';
import { findPaneContentTab } from './client-modules/packages/client/ui-dockkit/src/client/index.js';
import { GUIDE_KIND, isContentTab, pageAddress } from './client-modules/packages/client/ui-sidebar-right/src/client/contract/seed.js';
export function intentsFor(sessionId, actions, openTab, closeTab, splitPane) {
    return {
        focusTab: (tabId) => { actions.focusTab(sessionId, tabId); },
        focusPane: (paneId) => { actions.focusPane(sessionId, paneId); },
        splitPane: splitPane ?? ((paneId) => { actions.splitPane(sessionId, paneId); }),
        // The guide is unique per pane: the control is drawn only while its pane
        // holds none (`canAddTab` below) and asks for one there without regard to
        // guides in other panes; the store settles the open on a guide the pane
        // already holds, so the ask is idempotent all the same.
        addTab: (paneId) => { openTab(GUIDE_KIND, { paneId, revealIfOpened: false }); },
        closeTab: closeTab ?? ((tabId) => { actions.closeTab(sessionId, tabId); }),
        duplicateTab: (tabId) => { actions.duplicateTab(sessionId, tabId); },
        floatTab: (tabId, rect) => { actions.floatTab(sessionId, tabId, rect); },
        unfloatPane: (paneId) => { actions.unfloatPane(sessionId, paneId); },
        placeTab: (tabId, toPaneId, index) => { actions.placeTab(sessionId, tabId, toPaneId, index); },
        dropTab: (tabId, paneId, zone) => { actions.dropTab(sessionId, tabId, paneId, zone); },
        moveFloat: (paneId, x, y) => { actions.moveFloat(sessionId, paneId, x, y); },
        resizeFloat: (paneId, rect) => { actions.resizeFloat(sessionId, paneId, rect); },
        resizeSplit: (splitId, sizes) => { actions.resizeSplit(sessionId, splitId, sizes); },
    };
}
export function retainsBody(tab, definition) {
    return definition !== undefined && (definition.keepMounted === true || isContentTab(tab));
}
export function guideIn(layout, paneId) {
    return findPaneContentTab(layout, paneId, pageAddress(GUIDE_KIND), GUIDE_KIND);
}
export function tabLayout(state, preview) {
    const root = getNode(state, state.rootId);
    if (root.kind === 'split' && (root.axis !== 'row' || root.children.length !== 2)) {
        throw new Error('DockLayout requires one pane or two horizontally split panes');
    }
    const panes = root.kind === 'pane' ? [root] : root.children.map(id => getPane(state, id));
    const sizes = root.kind === 'split' ? preview?.splitId === root.id ? preview.sizes : root.sizes : [1];
    const columns = sizes.map(size => `minmax(0, ${size}fr)`).join(' 0px ');
    const hosts = Object.values(state.tabs).sort((a, b) => a.id.localeCompare(b.id)).map(tab => {
        const pane = findTabPane(state, tab.id);
        return { tab, pane, column: panes.findIndex(candidate => candidate.id === pane.id) };
    });
    return { root, columns, hosts, panes };
}
export function hostState(state, pane, tab, active, keepMounted) {
    const floating = pane.host === 'float';
    const selected = floating || pane.activeTabId === tab.id;
    const visible = active && selected && (floating || state.expanded);
    const retained = keepMounted?.(tab) ?? false;
    return { floating, selected, visible, retained };
}
export function bodyMounted(visited, retained, active, selected) { return visited && (retained || (active && selected)); }
export function floatPlacement(state, pane, floating, floats) {
    const lifted = floating && floats.preview?.paneId === pane.id ? floats.preview.rect : undefined;
    const rect = floating ? floats.rectOf(pane.id, floatRect(pane)) : undefined;
    const depth = lifted === undefined ? state.floats.indexOf(pane.id) + 1 : state.floats.length + 1;
    return { lifted, rect, depth };
}
export function syncTabFocus(host, visible, tab, focusRequest) {
    // Both refs target unconditional descendants attached before these effects.
    const section = host.current;
    section.inert = !visible;
    const focused = document.activeElement;
    if (!visible && focused instanceof HTMLElement && section.contains(focused))
        focused.blur();
    const request = focusRequest.current;
    if (!visible || request?.tabId !== tab.id)
        return;
    focusRequest.current = undefined;
    // Preserve deliberate focus taken by another control or the newly shown body.
    if (focused !== null && focused !== document.body && focused !== document.documentElement && focused !== request.origin)
        return;
    const strip = section.querySelector('[data-dockkit-strip]');
    const chip = [...strip?.querySelectorAll('[data-dockkit-tab]') ?? []]
        .find(element => element.dataset.dockkitTab === tab.id);
    chip?.focus({ preventScroll: true });
}
export function selectTab(state, focusRequest, callbacks) {
    return (tabId) => {
        // Only changing the selected body replaces its strip; pane-only focus does not.
        focusRequest.current = findTabPane(state, tabId).activeTabId === tabId
            ? undefined : { tabId, origin: document.activeElement };
        callbacks.onFocusTab(tabId);
    };
}
