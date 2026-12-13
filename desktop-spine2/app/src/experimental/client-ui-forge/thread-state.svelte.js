// Port of client-ui-forge/src/client/thread-state.ts: the review threads of the shown change request, read while the
// panel shows, and placed on the files of the shown changes. `useThreadRead` and `usePlacedThreads` become
// `createThreadRead` and `createPlacedThreads`, called during component initialization with getters.
//
// Known difference (identity): a React hook returns a new thread read result (including the empty fallback for a change request other than the one read) on every render of its owner, even one whose input is
// unchanged. Svelte has no owner render to key that on, so this port makes a new one exactly when an input changes. The
// only consumer in the original, ChangesTab.tsx (:843, :994, :1296), reads these values in render and through its `live`
// ref, with no effect, memo or callback depending on their identity, so the difference is not observable (ui1h/ui1i
// review).
import { untrack } from 'svelte';
import { rendered } from '../shared/rendered.svelte.js';
import { placeThread } from '../../client-modules/packages/experimental/client-ui-forge/src/client/review-threads.js';

/**
 * Read the review threads of the shown change request while the panel shows, again when the change request, its head,
 * its update time, or the status read changes, on a retry (`attempt`, which also asks for a fresh read), and after a
 * write (`revision`). A read of a head that moved on is dropped; a failure keeps the threads read earlier for the same
 * change request; a provider that reads no reviews shows none and no failure.
 * @param {() => {visible: boolean, url: string | null, head: string | null, updatedAt: string | null, statusAt: number | null,
 *   attempt: number, revision: number, read: Function}} input - the shown change request and the reader.
 * @returns {{readonly current: {review: object | null, failure: string | null}}} as the last flush shows it
 *   (rendered.svelte.js).
 */
export function createThreadRead(input) {
  let state = $state.raw({ url: null, review: null, failure: null });
  let readAttempt = untrack(() => input().attempt);
  // One derived per value the original effect lists: a new input object with equal values reads nothing again.
  const visible = $derived(input().visible);
  const url = $derived(input().url);
  const head = $derived(input().head);
  const updatedAt = $derived(input().updatedAt);
  const statusAt = $derived(input().statusAt);
  const attempt = $derived(input().attempt);
  const revision = $derived(input().revision);
  const read = $derived(input().read);
  $effect(() => {
    void updatedAt; void statusAt; void revision;
    // The values this read was started with, which its answer is kept under.
    const shown = url, shownHead = head, reader = read, tried = attempt;
    if (!visible || shown === null || shownHead === null) return;
    const fresh = readAttempt !== tried;
    readAttempt = tried;
    const controller = new AbortController();
    void untrack(() => reader(shown, shownHead, fresh, controller.signal)).then((result) => {
      if (controller.signal.aborted) return;
      if (result.ok) {
        state = { url: shown, review: result.value, failure: null };
        return;
      }
      const { code, message } = result.error;
      if (code === 'forgePanel/stale-head') return;
      const previous = untrack(() => state);
      state = { url: shown, review: previous.url === shown ? previous.review : null,
        failure: code === 'forgePanel/review-unsupported' ? null : message };
    });
    return () => { controller.abort(); };
  });
  // The state read for the shown change request itself (with its `url`), as the original returns it; otherwise a new
  // empty read for each render of the owner (each new input).
  return rendered(() => {
    void input();
    return state.url === url ? state : { review: null, failure: null };
  });
}

const NONE = { entries: [], files: new Map(), unresolved: new Map() };

/**
 * Place each thread on the shown changes, grouped by file: on lines, on the file, or outdated, with the unresolved
 * threads counted per file.
 * @param {() => object | null} review - the threads read.
 * @param {() => {commits: string[] | null, end: string | null} | null} view - the shown changes.
 * @returns {{readonly current: {entries: object[], files: Map, unresolved: Map}}} as the last flush shows it, recomputed only when the review,
 *   the shown end commit, or the shown commits change, as the original's memo is.
 */
export function createPlacedThreads(review, view) {
  // Each input through its own derived: an unchanged value stops there, so `placed` reruns only for a changed one.
  const shown = $derived(review());
  const commits = $derived(view()?.commits ?? null);
  const end = $derived(view()?.end ?? null);
  const placed = $derived.by(() => {
    const read = shown, shownEnd = end, shownCommits = commits;
    if (read === null || shownEnd === null) return NONE;
    const entries = [];
    const files = new Map();
    const unresolved = new Map();
    for (const thread of read.threads) {
      const place = placeThread(thread, { head: read.headSha, end: shownEnd, commits: shownCommits });
      entries.push({ thread, place });
      let group = files.get(thread.path);
      if (group === undefined) {
        group = { lines: [], file: [], outdated: [], unresolved: 0 };
        files.set(thread.path, group);
      }
      if (place.kind === 'line') group.lines.push({ thread, place });
      else if (place.kind === 'file') group.file.push(thread);
      else if (place.kind === 'outdated') group.outdated.push(thread);
      if (!thread.resolved) {
        group.unresolved += 1;
        unresolved.set(thread.path, group.unresolved);
      }
    }
    return { entries, files, unresolved };
  });
  return rendered(() => placed);
}
