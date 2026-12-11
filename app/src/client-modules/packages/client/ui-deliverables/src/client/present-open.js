import { createSnapshotStore } from "../../../../../../ported/packages/client/store/src/index.ts";
import { changedFileUrl } from "../changes.js";
import { presentedFileUrl, PRESENT_HOST_ROUTE, isPresentedHost } from "../presented.js";
export class PresentedOpenController {
    state = createSnapshotStore({});
    host = createSnapshotStore(null);
    loading;
    metadata = new AbortController();
    lifetime = new AbortController();
    pending = new Set();
    open(sessionId, seq, index, action = 'open', application) {
        return this.openUrl(presentedFileUrl(sessionId, seq, index), action, application);
    }
    openChanged(sessionId, seq, index, action = 'open', application) {
        return this.openUrl(changedFileUrl(sessionId, seq, index), action, application);
    }
    async openUrl(url, action, application) {
        const phase = this.state.getSnapshot()[url];
        if (this.lifetime.signal.aborted || phase === 'opening' || phase === 'revealing')
            return { kind: 'skipped' };
        this.state.update((state) => { state[url] = action === 'open' ? 'opening' : 'revealing'; });
        const task = this.request(url, action, application);
        this.pending.add(task);
        try {
            return await task;
        }
        finally {
            this.pending.delete(task);
        }
    }
    async loadHost() {
        if (this.lifetime.signal.aborted)
            return;
        if (this.loading !== undefined)
            return this.loading;
        this.host.set(null);
        const task = this.readHost(AbortSignal.any([this.lifetime.signal, this.metadata.signal]));
        this.loading = task;
        this.pending.add(task);
        try {
            await task;
        }
        finally {
            if (this.loading === task)
                this.loading = undefined;
            this.pending.delete(task);
        }
    }
    resetHost() {
        const wasLoading = this.loading !== undefined;
        this.metadata.abort();
        this.metadata = new AbortController();
        this.loading = undefined;
        this.host.set(null);
        if (wasLoading)
            void this.loadHost();
    }
    async readHost(signal) {
        let host = 'error';
        try {
            const response = await fetch(PRESENT_HOST_ROUTE, { signal });
            if (response.ok) {
                const value = await response.json();
                if (isPresentedHost(value))
                    host = value;
            }
        }
        catch {
            host = 'error';
        }
        if (!signal.aborted)
            this.host.set(host);
    }
    async dispose() {
        this.lifetime.abort();
        await Promise.all(this.pending);
    }
    async request(url, action, application) {
        const failure = action === 'open' ? 'error' : 'revealError';
        let phase;
        try {
            const target = action === 'reveal' ? `${url}&action=reveal`
                : application === undefined ? url : `${url}&application=${encodeURIComponent(application)}`;
            const response = await fetch(target, { method: 'POST', signal: this.lifetime.signal });
            if (!response.ok)
                phase = response.status === 422 ? 'nativeUnavailable' : failure;
        }
        catch {
            phase = failure;
        }
        if (!this.lifetime.signal.aborted) {
            this.state.update((state) => {
                if (phase === undefined)
                    Reflect.deleteProperty(state, url);
                else
                    state[url] = phase;
            });
        }
        if (this.lifetime.signal.aborted)
            return { kind: 'skipped' };
        if (phase === undefined)
            return { kind: action === 'open' ? 'opened' : 'revealed' };
        return { kind: 'failed', failure: action === 'reveal' ? 'revealError' : 'openError' };
    }
}
