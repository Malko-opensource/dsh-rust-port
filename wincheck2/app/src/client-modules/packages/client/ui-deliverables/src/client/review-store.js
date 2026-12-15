import { defineStore } from "../../../../../../ported/packages/client/store/src/index.ts";
function bucket(state, tabId) {
    const tab = state.byTab[tabId];
    if (tab === undefined)
        throw new Error(`ui-deliverables: no review state for tab "${tabId}"`);
    return tab;
}
export function createReviewStore() {
    return defineStore({
        init: () => ({ byTab: {} }),
        actions: {
            navigated: (d, tabId, revision, index) => {
                const tab = d.byTab[tabId];
                if (tab === undefined)
                    d.byTab[tabId] = { index, split: true, wrap: false, navigated: revision };
                else {
                    tab.index = index;
                    tab.navigated = revision;
                }
            },
            selected: (d, tabId, index) => { bucket(d, tabId).index = index; },
            toggledSplit: (d, tabId) => { const tab = bucket(d, tabId); tab.split = !tab.split; },
            toggledWrap: (d, tabId) => { const tab = bucket(d, tabId); tab.wrap = !tab.wrap; },
            forget: (d, tabId) => {
                d.byTab = Object.fromEntries(Object.entries(d.byTab).filter(([id]) => id !== tabId));
            },
        },
    });
}
