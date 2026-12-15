// Port of useFileReview in client-ui-forge/src/client/ReviewThread.tsx: `fileReview(actions, path)` read in a
// $derived or template subscribes to the browser store of the review actions while read, as useSyncExternalStore does.
import { createSubscriber } from 'svelte/reactivity';
import { EMPTY_FILE_REVIEW } from './review-queue.js';

// One subscription per store, released once nothing reads it.
const watchers = new WeakMap();

/**
 * Subscribe only to comments that belong to the displayed file and source.
 * @param actions - review actions and their browser store.
 * @param path - displayed file path.
 * @returns stable file-scoped comments and write availability.
 */
export function fileReview(actions, path) {
  const records = actions?.records;
  if (records == null) return EMPTY_FILE_REVIEW;
  let watch = watchers.get(records);
  if (watch === undefined) {
    watch = createSubscriber(update => records.subscribe(update));
    watchers.set(records, watch);
  }
  watch();
  return records.fileComments(path, actions.source);
}
