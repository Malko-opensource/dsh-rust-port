// Port of client-ui-forge/src/client/review-page/review-store.ts (types removed; behavior and comments as in the original).
/**
 * Choices of the review page that outlive its mount: the change request shown in full, its tab, whether the list column
 * hides, which list sections fold, the host or repository the lists are narrowed to, the search text, the conversation the page
 * started for each change request, and the changes view's choices for each change request.
 */
import { defineStore } from '../../../ported/packages/client/store/src/index.ts';
import { changesActions } from '../../../client-modules/packages/experimental/client-ui-forge/src/client/changes-store.js';
import { mergeRepositories } from '../../../client-modules/packages/experimental/client-ui-forge/src/client/review-page/review-lists.js';
/**
 * Name the changes view of a change request in the store's `byTab`.
 * @param url - web URL of the change request.
 * @returns the tab id the view keeps its choices under.
 */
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
    /**
     * Show the changes tab with one commit chosen in the changes view of a change request, which keeps its choices from
     * the time the detail first shows.
     */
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
    /**
     * Record the repositories the lists read in every repository name: a complete read replaces the record, and a read
     * still under way or failed in part adds to it.
     */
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
/**
 * Declare the review page's choices, kept by the framework for the page entry's lifetime.
 * @returns the entry's store handle.
 */
export function createReviewStore() {
    return defineStore({
        init: () => ({
            selected: null, tab: 'summary', listHidden: false, folded: {}, scope: null, repositories: [], query: '', directOnly: false, conversations: {}, view: 'detailed', unseenQuotes: {}, byTab: {},
        }),
        actions: reviewActions,
    });
}
