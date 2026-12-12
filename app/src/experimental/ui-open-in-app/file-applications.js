// Port of packages/client/ui-open-in-app/src/client/file-applications.ts: association reads shared by mounted controls
// using the same reader and target. The retained-entry core is framework-free; fileApplications() in
// file-applications.svelte.js binds it to a component as the original useFileApplications hook does.
import { createSnapshotStore } from '../../ported/packages/client/store/src/index.ts';

/** Snapshot before the first answer: loading, nothing known. */
export const EMPTY = { apps: [], loading: true, failed: false };
const readers = new WeakMap();

/**
 * Each mounted consumer retains the query; the last release cancels and discards it.
 * @param query - stable reader scoped to the serving Host; failures resolve to null.
 * @param target - path or authenticated route identifying the current file.
 * @param listener - called on each published answer.
 * @returns release.
 */
export function retainFileApplications(query, target, listener) {
  let targets = readers.get(query);
  if (targets === undefined) { targets = new Map(); readers.set(query, targets); }
  let entry = targets.get(target);
  const initial = entry === undefined;
  if (entry === undefined) {
    const created = {
      state: createSnapshotStore(EMPTY), users: 0, controller: null,
      refresh: () => {
        created.controller?.abort();
        const controller = new AbortController();
        created.controller = controller;
        void query(target, controller.signal).then((apps) => {
          if (!controller.signal.aborted) created.state.set({ apps: apps ?? [], loading: false, failed: apps === null });
        });
      },
    };
    entry = created;
    targets.set(target, entry);
  }
  const retained = entry;
  retained.users += 1;
  const release = retained.state.subscribe(listener);
  if (initial) retained.refresh();
  return () => {
    release();
    retained.users -= 1;
    if (retained.users === 0) {
      retained.controller?.abort();
      targets.delete(target);
    }
  };
}

/** @returns the shared answer for the query and target, or EMPTY while no consumer retains it. */
export function fileApplicationsSnapshot(query, target) {
  return readers.get(query)?.get(target)?.state.getSnapshot() ?? EMPTY;
}

/** Re-query a retained target (shared by every consumer of it); nothing while none retains it. */
export function refreshFileApplications(query, target) {
  readers.get(query)?.get(target)?.refresh();
}
