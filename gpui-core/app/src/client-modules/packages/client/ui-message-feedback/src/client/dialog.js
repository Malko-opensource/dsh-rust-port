import { createSnapshotStore } from "../../../../../../ported/packages/client/store/src/index.ts";
const CLOSED = {
    target: null, category: null, text: '', submitting: false, failure: null,
};
export class FeedbackDialogController {
    submit;
    state = createSnapshotStore({ ...CLOSED, toast: 0 });
    generation = 0;
    toastSeq = 0;
    constructor(submit) {
        this.submit = submit;
    }
    open(target) {
        this.generation += 1;
        this.state.set({ ...CLOSED, target, toast: this.state.getSnapshot().toast });
    }
    dismiss() {
        this.generation += 1;
        this.state.set({ ...CLOSED, toast: this.state.getSnapshot().toast });
    }
    edit(draft) {
        const s = this.state.getSnapshot();
        if (s.target === null || s.submitting)
            return;
        this.state.set({ ...s, ...draft });
    }
    async submitDraft() {
        const s = this.state.getSnapshot();
        if (s.target === null || s.submitting)
            return;
        const generation = this.generation;
        this.state.set({ ...s, submitting: true, failure: null });
        const text = s.text.trim();
        const result = await this.submit(s.target, {
            ...(text.length === 0 ? {} : { text }),
            ...(s.category === null ? {} : { category: s.category }),
        });
        if (result.ok) {
            if (generation === this.generation)
                this.dismiss();
            this.acknowledge();
            return;
        }
        if (generation !== this.generation)
            return;
        this.state.set({ ...this.state.getSnapshot(), submitting: false, failure: result.error.code, toast: 0 });
    }
    dismissFailure() {
        const s = this.state.getSnapshot();
        this.state.set({ ...s, failure: null });
    }
    acknowledge() {
        this.toastSeq += 1;
        this.state.set({ ...this.state.getSnapshot(), toast: this.toastSeq });
    }
    dismissToast(seq) {
        const s = this.state.getSnapshot();
        if (s.toast === seq)
            this.state.set({ ...s, toast: 0 });
    }
    dispose() {
        this.generation += 1;
        this.state.set({ ...CLOSED, toast: 0 });
    }
}
