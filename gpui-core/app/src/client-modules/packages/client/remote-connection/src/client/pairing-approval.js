import { createSnapshotStore } from "../../../../../../ported/packages/client/store/src/index.ts";
export class PairingApproval {
    remote;
    confirmed;
    state = createSnapshotStore({ available: false, busy: false, notice: null, sequence: 0 });
    controller;
    constructor(remote, confirmed) {
        this.remote = remote;
        this.confirmed = confirmed;
    }
    activate() {
        this.controller = new AbortController();
        this.state.set({ ...this.state.getSnapshot(), available: true });
    }
    async decide(id, decision) {
        const controller = this.controller;
        if (controller === undefined || this.state.getSnapshot().busy)
            return;
        const aborted = () => controller.signal.aborted;
        this.state.set({ ...this.state.getSnapshot(), busy: true, notice: null });
        let notice = 'failed';
        let result;
        try {
            result = await this.remote.decidePairing(id, decision, controller.signal);
        }
        catch (_requestFailure) {
        }
        if (result?.ok)
            notice = result.value;
        if (aborted())
            return;
        if (notice !== 'failed')
            await this.confirmed(id);
        if (aborted())
            return;
        this.state.set({ available: true, busy: false, notice, sequence: this.state.getSnapshot().sequence + 1 });
    }
    dismiss() { this.state.set({ ...this.state.getSnapshot(), notice: null }); }
    dispose() {
        this.controller?.abort();
        this.controller = undefined;
        this.state.set({ available: false, busy: false, notice: null, sequence: this.state.getSnapshot().sequence });
    }
}
