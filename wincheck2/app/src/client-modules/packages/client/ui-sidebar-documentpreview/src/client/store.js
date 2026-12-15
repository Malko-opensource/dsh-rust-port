import { defineStore } from "../../../../../../ported/packages/client/store/src/index.ts";
export function fresh() {
    return {
        autoRefresh: true,
        resourcesDirty: false,
        loadRevision: 0,
        version: undefined,
        observedVersion: undefined,
        pages: {},
        eof: false,
        loading: false,
        failure: undefined,
        scrollTop: 0,
        wrap: true,
        revision: undefined,
    };
}
function bucket(state, tabId) {
    return state.byTab[tabId] ??= fresh();
}
export function createTextStore() {
    return defineStore({
        init: () => ({ byTab: {} }),
        actions: {
            toggledAutoRefresh: (d, tabId) => {
                const state = bucket(d, tabId);
                state.autoRefresh = !state.autoRefresh;
            },
            resourceChanged: (d, tabId) => { bucket(d, tabId).resourcesDirty = true; },
            selected: (d, tabId, rendererId) => {
                if (rendererId === undefined)
                    delete bucket(d, tabId).rendererId;
                else
                    bucket(d, tabId).rendererId = rendererId;
            },
            loading: (d, tabId, mode, observedVersion, contentRendererId) => {
                const state = bucket(d, tabId);
                if (state.version === undefined && !state.loading)
                    state.observedVersion = observedVersion;
                if (contentRendererId === undefined)
                    delete state.contentRendererId;
                else
                    state.contentRendererId = contentRendererId;
                state.loading = true;
                state.failure = undefined;
                if (mode !== undefined)
                    state.mode = mode;
            },
            rendered: (d, tabId, revision, version) => {
                const state = d.byTab[tabId];
                if (state?.mode !== 'renderer' || state.loadRevision !== revision)
                    return;
                state.version = version;
                state.loading = false;
            },
            rendererFailed: (d, tabId, revision) => {
                const state = d.byTab[tabId];
                if (state?.mode !== 'renderer' || state.loadRevision !== revision)
                    return;
                state.loading = false;
            },
            complete: (d, tabId, file) => {
                const state = bucket(d, tabId);
                state.complete = file;
                state.version = file.version;
                state.eof = true;
                state.loading = false;
                state.failure = undefined;
            },
            page: (d, tabId, page) => {
                const state = bucket(d, tabId);
                if (state.version !== undefined && state.version !== page.version)
                    state.pages = {};
                state.version = page.version;
                state.pages[page.offset] = { text: page.text, lines: page.lines };
                state.eof = page.eof;
                state.loading = false;
                state.failure = undefined;
            },
            failed: (d, tabId, failure) => {
                const state = bucket(d, tabId);
                state.loading = false;
                state.failure = failure;
            },
            reset: (d, tabId) => {
                const state = bucket(d, tabId);
                state.resourcesDirty = false;
                state.loadRevision++;
                state.pages = {};
                delete state.complete;
                state.eof = false;
                state.version = undefined;
                state.observedVersion = undefined;
                state.loading = false;
                state.failure = undefined;
            },
            scrolled: (d, tabId, scrollTop) => {
                bucket(d, tabId).scrollTop = scrollTop;
            },
            toggledWrap: (d, tabId) => {
                const state = bucket(d, tabId);
                state.wrap = !state.wrap;
            },
            navigated: (d, tabId, revision) => {
                bucket(d, tabId).revision = revision;
            },
            forget: (d, tabId) => {
                const byTab = {};
                for (const [id, state] of Object.entries(d.byTab)) {
                    if (id !== tabId)
                        byTab[id] = state;
                }
                d.byTab = byTab;
            },
        },
    });
}
