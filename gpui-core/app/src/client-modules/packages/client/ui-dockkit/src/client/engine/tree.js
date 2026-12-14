export function assertNever(value, what) {
    throw new Error(`${what}: unhandled ${JSON.stringify(value)}`);
}
export function getNode(state, id) {
    const node = state.nodes[id];
    if (node === undefined)
        throw new Error(`layout: unknown node ${id}`);
    return node;
}
export function getPane(state, id) {
    const node = getNode(state, id);
    if (node.kind !== 'pane')
        throw new Error(`layout: ${id} is not a pane`);
    return node;
}
export function getSplit(state, id) {
    const node = getNode(state, id);
    if (node.kind !== 'split')
        throw new Error(`layout: ${id} is not a split`);
    return node;
}
export function getTab(state, id) {
    const tab = state.tabs[id];
    if (tab === undefined)
        throw new Error(`layout: unknown tab ${id}`);
    return tab;
}
export function floatRect(pane) {
    if (pane.host !== 'float' || pane.rect === undefined)
        throw new Error(`layout: ${pane.id} is not floating`);
    return pane.rect;
}
export function floatIndex(state, id) {
    const index = state.floats.indexOf(id);
    if (index < 0)
        throw new Error(`layout: floating pane ${id} is not in the z order`);
    return index;
}
export function onlyTabId(pane) {
    const tabId = pane.tabs[0];
    if (tabId === undefined || pane.tabs.length !== 1)
        throw new Error(`layout: ${pane.id} does not hold exactly one tab`);
    return tabId;
}
export function findParent(state, id) {
    for (const node of Object.values(state.nodes)) {
        if (node.kind === 'split' && node.children.includes(id))
            return node;
    }
    return undefined;
}
export function findTabPane(state, tabId) {
    for (const node of Object.values(state.nodes)) {
        if (node.kind === 'pane' && node.tabs.includes(tabId))
            return node;
    }
    throw new Error(`layout: tab ${tabId} has no pane`);
}
export function dockPaneIds(state) {
    const out = [];
    const walk = (id) => {
        const node = getNode(state, id);
        if (node.kind === 'pane') {
            out.push(node.id);
            return;
        }
        for (const child of node.children)
            walk(child);
    };
    walk(state.rootId);
    return out;
}
export function normalizeSizes(sizes) {
    const total = sizes.reduce((sum, size) => sum + size, 0);
    if (!(total > 0))
        throw new Error('layout: sizes must sum above zero');
    if (Math.abs(total - 1) < 1e-12)
        return [...sizes];
    return sizes.map(size => size / total);
}
export function entriesOf(record) {
    return Object.entries(record);
}
export function keysOf(record) {
    return Object.keys(record);
}
export function withNodes(state, updates) {
    const nodes = {};
    for (const [id, node] of entriesOf(state.nodes)) {
        if (!(id in updates))
            nodes[id] = node;
    }
    for (const [id, node] of entriesOf(updates)) {
        if (node !== null)
            nodes[id] = node;
    }
    return { ...state, nodes };
}
export function withTabs(state, updates) {
    const tabs = {};
    for (const [id, tab] of entriesOf(state.tabs)) {
        if (!(id in updates))
            tabs[id] = tab;
    }
    for (const [id, tab] of entriesOf(updates)) {
        if (tab !== null)
            tabs[id] = tab;
    }
    return { ...state, tabs };
}
export function insertAt(items, index, value) {
    const at = Math.max(0, Math.min(index, items.length));
    return [...items.slice(0, at), value, ...items.slice(at)];
}
export function removeAt(items, index) {
    return [...items.slice(0, index), ...items.slice(index + 1)];
}
export function neighbourTabId(tabs, removedIndex) {
    const remaining = removeAt(tabs, removedIndex);
    if (remaining.length === 0)
        return undefined;
    return remaining[Math.max(0, removedIndex - 1)];
}
export function paneWithTabs(pane, tabs, activeTabId) {
    return { ...pane, tabs, activeTabId };
}
export function replaceInParent(state, targetId, replacementId) {
    const parent = findParent(state, targetId);
    if (parent === undefined) {
        if (state.rootId !== targetId)
            throw new Error(`layout: ${targetId} is neither rooted nor parented`);
        return { ...state, rootId: replacementId };
    }
    const children = parent.children.map(child => child === targetId ? replacementId : child);
    return withNodes(state, { [parent.id]: { ...parent, children } });
}
function descend(state, choose) {
    let node = getNode(state, state.rootId);
    while (node.kind === 'split') {
        const next = choose(node);
        if (next === undefined)
            throw new Error(`layout: split ${node.id} has no children`);
        node = getNode(state, next);
    }
    return node.id;
}
export function firstDockPaneId(state) {
    return descend(state, split => split.children[0]);
}
export function topRightPaneId(state) {
    return descend(state, split => (split.axis === 'row' ? split.children.at(-1) : split.children[0]));
}
