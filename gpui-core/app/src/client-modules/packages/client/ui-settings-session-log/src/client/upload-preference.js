import { createSnapshotStore } from "../../../../../../ported/packages/client/store/src/index.ts";
export class UploadPreference {
    form;
    state = createSnapshotStore({ busy: false, notice: null, sequence: 0 });
    constructor(form) {
        this.form = form;
    }
    async setEnabled(enabled) {
        if (this.state.getSnapshot().busy)
            return;
        this.state.update((state) => { state.busy = true; state.notice = null; });
        let accepted = false;
        try {
            accepted = await this.form.set('enabled', enabled);
        }
        catch (_error) {
        }
        this.state.update((state) => {
            state.busy = false;
            state.notice = accepted ? 'saved' : 'failed';
            state.sequence++;
        });
    }
    dismiss() {
        this.state.update((state) => { state.notice = null; });
    }
}
