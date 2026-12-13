import { createSnapshotStore } from "../../../../../../ported/packages/client/store/src/index.ts";
import { DEFAULT_PERFORMANCE_USAGE } from "../chat-settings.js";
export class PerformanceUsagePolicy {
    host;
    unsubscribe;
    mode = createSnapshotStore(DEFAULT_PERFORMANCE_USAGE);
    constructor(host) {
        this.host = host;
        const adopt = () => {
            const accepted = host.getSnapshot().value?.performanceUsage;
            if (accepted !== undefined)
                this.mode.set(accepted);
        };
        this.unsubscribe = host.subscribe(adopt);
        adopt();
    }
    dispose() { this.unsubscribe(); }
    setMode(mode) {
        if (mode === this.mode.getSnapshot())
            return;
        this.mode.set(mode);
        void this.host.set('performanceUsage', mode);
    }
}
