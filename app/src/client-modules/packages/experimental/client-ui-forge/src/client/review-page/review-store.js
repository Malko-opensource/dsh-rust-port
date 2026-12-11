import { defineStore } from "../../../../../../../ported/packages/client/store/src/index.ts";
import { changesActions } from "../changes-store.js";
import { mergeRepositories } from "./review-lists.js";
export function changesTabOf(url) {
    return `review:${url}`;
}
const reviewActions = {
    ...changesActions,
    select: (state, url) => {
        state.selected = url;
        state.tab = 'summary';
    },
    tabbed: (state, tab) => {
        state.tab = tab;
        if (tab === 'chat' && state.selected !== null)
            state.unseenQuotes[state.selected] = 0;
    },
    openedCommit: (state, url, sha) => {
        changesActions.committed(state, changesTabOf(url), { from: sha, to: sha });
        state.tab = 'changes';
    },
    viewed: (state, view) => { state.view = view; },
    quoted: (state, url) => {
        if (state.selected === url && state.tab === 'chat')
            return;
        state.unseenQuotes[url] = (state.unseenQuotes[url] ?? 0) + 1;
    },
    toggledList: (state) => { state.listHidden = !state.listHidden; },
    folded: (state, filter) => { state.folded[filter] = state.folded[filter] !== true; },
    scopedTo: (state, scope) => { state.scope = scope; },
    listed: (state, repositories, complete) => {
        const next = complete ? mergeRepositories(repositories) : mergeRepositories(state.repositories, repositories);
        const names = (list) => list.map(item => `${item.host} ${item.owner}/${item.name}`).join('\n');
        if (names(next) !== names(state.repositories))
            state.repositories = [...next];
    },
    searched: (state, query) => { state.query = query; },
    toggledDirect: (state) => { state.directOnly = !state.directOnly; },
    conversed: (state, url, session) => {
        if (session === null)
            state.conversations = Object.fromEntries(Object.entries(state.conversations).filter(([key]) => key !== url));
        else
            state.conversations[url] = session;
    },
};
export function createReviewStore() {
    return defineStore({
        init: () => ({
            selected: null, tab: 'summary', listHidden: false, folded: {}, scope: null, repositories: [], query: '', directOnly: false, conversations: {}, view: 'detailed', unseenQuotes: {}, byTab: {},
        }),
        actions: reviewActions,
    });
}
