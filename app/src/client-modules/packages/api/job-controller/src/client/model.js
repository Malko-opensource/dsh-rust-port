import { notifySubscribers } from "../../../../../../ported/packages/client/store/src/index.ts";
const RENDER_TAIL_LIMIT = 128 * 1024;
export class ClientJobsModel {
    rowsBySession = new Map();
    observedStates = new Map();
    listeners = new Set();
    snapshotCache = { rows: {}, observed: {} };
    snapshotDirty = false;
    getSnapshot() {
        if (this.snapshotDirty) {
            const rows = {};
            for (const [id, jobs] of this.rowsBySession)
                rows[id] = jobs;
            const observed = {};
            for (const [id, state] of this.observedStates)
                observed[id] = state.view;
            this.snapshotCache = { rows, observed };
            this.snapshotDirty = false;
        }
        return this.snapshotCache;
    }
    subscribe(listener) {
        this.listeners.add(listener);
        return () => { this.listeners.delete(listener); };
    }
    rowsReplaced(sessionId, jobs) {
        const key = String(sessionId);
        if (jobs.length === 0) {
            if (!this.rowsBySession.delete(key))
                return;
        }
        else {
            this.rowsBySession.set(key, jobs);
        }
        this.changed();
    }
    rowsDropped(sessionId) {
        if (!this.rowsBySession.delete(String(sessionId)))
            return;
        this.changed();
    }
    cursorOf(id) {
        return this.observedStates.get(String(id))?.cursor;
    }
    observeOpened(id, frame) {
        const existing = this.observedStates.get(String(id));
        const freshPastHead = (existing === undefined || existing.view.text === '') && frame.from > 0;
        const view = {
            jobId: id,
            text: existing?.view.text ?? '',
            gapBefore: (existing?.view.gapBefore ?? false) || frame.from < frame.job.output.earliest || freshPastHead,
            streaming: true,
        };
        this.observedStates.set(String(id), { view, cursor: frame.from });
        this.changed();
    }
    observeOutput(id, frame) {
        const state = this.observedStates.get(String(id));
        if (state === undefined)
            return;
        let text = state.view.text + frame.chunks.map(chunk => chunk.text).join('');
        let gapBefore = state.view.gapBefore || frame.lossy === true
            || frame.chunks.some(chunk => chunk.gapBefore === true);
        if (text.length > RENDER_TAIL_LIMIT) {
            let cut = text.length - RENDER_TAIL_LIMIT;
            const unit = text.charCodeAt(cut);
            if (unit >= 0xDC00 && unit <= 0xDFFF)
                cut += 1;
            text = text.slice(cut);
            gapBefore = true;
        }
        state.view = { ...state.view, text, gapBefore };
        state.cursor = frame.next;
        this.changed();
    }
    observeSettled(id) {
        const state = this.observedStates.get(String(id));
        if (state === undefined)
            return;
        state.view = { ...state.view, streaming: false };
        this.changed();
    }
    observeFailed(id, error) {
        const state = this.observedStates.get(String(id));
        if (state === undefined) {
            this.observedStates.set(String(id), {
                view: { jobId: id, text: '', gapBefore: false, streaming: false, error: String(error) },
                cursor: undefined,
            });
            this.changed();
            return;
        }
        state.view = { ...state.view, streaming: false, error: String(error) };
        this.changed();
    }
    observeStopped(id) {
        if (!this.observedStates.delete(String(id)))
            return;
        this.changed();
    }
    changed() {
        this.snapshotDirty = true;
        notifySubscribers(this.listeners, 'jobs');
    }
}
