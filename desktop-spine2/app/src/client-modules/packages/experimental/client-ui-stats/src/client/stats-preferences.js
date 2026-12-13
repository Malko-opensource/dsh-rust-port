import { createSnapshotStore } from "../../../../../../ported/packages/client/store/src/index.ts";
export function createStatsPreferences() {
    return createSnapshotStore({
        mode: 'newest',
        showTotals: false,
        showEvents: false,
        showContextDelta: false,
        contextMode: 'latest',
    }, { persist: { name: 'dsh.stats.preferences' } });
}
