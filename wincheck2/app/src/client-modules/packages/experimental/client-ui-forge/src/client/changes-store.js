import { defineStore } from "../../../../../../ported/packages/client/store/src/index.ts";
function bucket(state, tabId) {
    const tab = state.byTab[tabId];
    if (tab === undefined)
        throw new Error(`forge-panel: no changes state for tab "${tabId}"`);
    return tab;
}
export const changesActions = {
    navigated: (d, tabId, revision) => {
        const tab = d.byTab[tabId];
        if (tab === undefined) {
            d.byTab[tabId] = {
                scope: 'branch', head: null, base: null, commits: null, lens: 'all', filterLens: null, hideTests: false, split: true, wrap: true, navigated: revision,
            };
        }
        else
            tab.navigated = revision;
    },
    scoped: (d, tabId, scope) => {
        const tab = bucket(d, tabId);
        tab.scope = scope;
        tab.commits = null;
    },
    headed: (d, tabId, head) => {
        const tab = bucket(d, tabId);
        tab.head = head;
        tab.base = null;
        tab.commits = null;
        if (head !== null && head.worktree === null)
            tab.scope = 'branch';
    },
    rooted: (d, tabId, worktree) => {
        const tab = bucket(d, tabId);
        if (tab.head === null)
            return;
        tab.head = { ...tab.head, worktree };
        if (worktree === null)
            tab.scope = 'branch';
    },
    based: (d, tabId, base) => {
        const tab = bucket(d, tabId);
        tab.base = base;
        tab.commits = null;
    },
    committed: (d, tabId, commits) => { bucket(d, tabId).commits = commits; },
    lensed: (d, tabId, lens) => { bucket(d, tabId).lens = lens; },
    filtered: (d, tabId, lens) => { bucket(d, tabId).filterLens = lens; },
    toggledTests: (d, tabId) => {
        const tab = bucket(d, tabId);
        tab.hideTests = !tab.hideTests;
        if (tab.hideTests && tab.lens === 'test')
            tab.lens = 'all';
    },
    toggledSplit: (d, tabId) => {
        const tab = bucket(d, tabId);
        tab.split = !tab.split;
    },
    toggledWrap: (d, tabId) => {
        const tab = bucket(d, tabId);
        tab.wrap = !tab.wrap;
    },
    forget: (d, tabId) => {
        d.byTab = Object.fromEntries(Object.entries(d.byTab).filter(([id]) => id !== tabId));
    },
};
export function createChangesStore() {
    return defineStore({ init: () => ({ byTab: {} }), actions: changesActions });
}
