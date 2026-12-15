// Port of client-ui-forge/src/client/branch-search.tsx (useBranchSearch) and BranchPicker.tsx (useBranchPicker): the
// search shared by the branch pickers. The React hooks become rune state owned by the calling component; `shown`,
// `visible` and `list` are getters so the read effect tracks them like the hook's dependency list.
import { untrack } from 'svelte';

/** Milliseconds between the last keystroke of a search and the listing it reads. */
const SEARCH_DELAY_MS = 150;

/**
 * Read the branches of a picker while its menu is shown: at once on opening and on a retry, and after a pause while
 * the search text changes. Each new read cancels the one before; the last listing stays until the next arrives.
 * Call during component initialization.
 */
export function createBranchSearch(shown, list) {
  let query = $state('');
  let attempt = $state(0);
  let listing = $state.raw(null);
  $effect(() => {
    if (!shown()) return;
    const text = query;
    void attempt;
    const read = list();
    return untrack(() => {
      const controller = new AbortController();
      const timer = setTimeout(() => {
        void read(text, controller.signal).then((result) => { if (!controller.signal.aborted) listing = result; });
      }, text === '' ? 0 : SEARCH_DELAY_MS);
      return () => {
        clearTimeout(timer);
        controller.abort();
      };
    });
  });
  return {
    get query() { return query; },
    setQuery(next) { query = next; },
    get listing() { return listing; },
    retry() { attempt += 1; },
    reset() { query = ''; },
  };
}

/**
 * Keep a picker's menu and its search: opening and each search read the listing again, and a hidden tab keeps the
 * menu closed. Call during component initialization.
 */
export function createBranchPicker(visible, list) {
  let open = $state(false);
  const shown = () => visible() && open;
  const search = createBranchSearch(shown, list);
  const close = () => {
    open = false;
    search.reset();
  };
  return {
    get query() { return search.query; },
    setQuery: search.setQuery,
    get listing() { return search.listing; },
    retry: search.retry,
    reset: search.reset,
    get shown() { return shown(); },
    close,
    toggle() { if (shown()) close(); else open = true; },
  };
}

/**
 * The status a branch menu shows instead of its rows (see BranchSearchStatus.svelte): reading, a failed read with a
 * retry, or no matching branch; null while the menu shows rows.
 */
export function branchSearchStatus({ listing, empty, retry, className, t }) {
  if (listing === null) return { kind: 'loading', className, t };
  if (!listing.ok) return { kind: 'failed', className, retry, t };
  return empty ? { kind: 'empty', className, t } : null;
}
