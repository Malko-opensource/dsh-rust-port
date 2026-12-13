// The component binding of file-applications.js (the original useFileApplications hook): retained while enabled, the
// current answer for the current target and reader, and the shared refresh.
import { EMPTY, fileApplicationsSnapshot, refreshFileApplications, retainFileApplications } from './file-applications.js';

/**
 * @param target - () => path or authenticated route of the current file.
 * @param query - () => stable reader scoped to the serving Host.
 * @param enabled - () => whether a native desktop is available.
 * @returns { apps, loading, failed, refresh } read reactively.
 */
export function fileApplications(target, query, enabled) {
  let version = $state(0);
  $effect.pre(() => {
    const t = target(), q = query();
    if (!enabled()) return;
    return retainFileApplications(q, t, () => { version += 1; });
  });
  const state = $derived.by(() => {
    void version;
    return enabled() ? fileApplicationsSnapshot(query(), target()) : EMPTY;
  });
  return {
    get apps() { return state.apps; },
    get loading() { return state.loading; },
    get failed() { return state.failed; },
    refresh: () => { refreshFileApplications(query(), target()); },
  };
}
