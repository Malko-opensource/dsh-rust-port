import { createSnapshotStore, } from "../../../../../../../ported/packages/client/store/src/index.ts";
import { BUSY_ENTER_FIELD, DEFAULT_BUSY_ENTER_BEHAVIOR } from "../../submission-settings.js";
export { DEFAULT_BUSY_ENTER_BEHAVIOR } from "../../submission-settings.js";
export function resolveSubmitMode(preferred, running, gesture, steeringAvailable) {
    if (!running || !steeringAvailable)
        return 'queue';
    if (gesture === 'enter')
        return preferred;
    return preferred === 'queue' ? 'steer' : 'queue';
}
export class ComposerSubmissionPolicy {
    busyEnter = createSnapshotStore(DEFAULT_BUSY_ENTER_BEHAVIOR);
    unsubscribe;
    host;
    constructor(host) {
        this.host = host;
        if (host !== undefined) {
            this.unsubscribe = host.subscribe(() => { this.adopt(host); });
            this.adopt(host);
        }
    }
    dispose() { this.unsubscribe?.(); }
    setBusyEnter(behavior) {
        if (this.busyEnter.getSnapshot() === behavior)
            return;
        this.busyEnter.set(behavior);
        void this.host?.set(BUSY_ENTER_FIELD, behavior);
    }
    adopt(host) {
        const section = host.getSnapshot().value;
        if (section === undefined || this.busyEnter.getSnapshot() === section.busyEnter)
            return;
        this.busyEnter.set(section.busyEnter);
    }
}
