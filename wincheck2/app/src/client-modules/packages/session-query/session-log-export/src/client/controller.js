import { createSnapshotStore } from "../../../../../../ported/packages/client/store/src/index.ts";
import { SESSION_LOG_EXPORT_ROUTE } from "../routes.js";
const INITIAL = { bySession: {} };
export function sessionLogZipFilename(sessionId) {
    return `dsh-session-${String(sessionId).replace(/[^A-Za-z0-9_-]/g, '_')}.zip`;
}
export function downloadUrl(url, filename) {
    const anchor = document.createElement('a');
    anchor.href = url;
    anchor.download = filename;
    anchor.click();
}
function messageOf(error) {
    return error instanceof Error ? error.message : String(error);
}
export class SessionLogDownloadController {
    fetcher;
    save;
    store = createSnapshotStore(INITIAL);
    active = new Map();
    disposed = false;
    nextOrder = 0;
    constructor(fetcher = (input, init) => fetch(input, init), save = downloadUrl) {
        this.fetcher = fetcher;
        this.save = save;
    }
    download(sessionId) {
        const existing = this.active.get(sessionId);
        if (existing !== undefined)
            return existing.done;
        if (this.disposed)
            return Promise.resolve();
        const abort = new AbortController();
        const done = this.run(sessionId, abort.signal, this.nextOrder++).finally(() => {
            this.active.delete(sessionId);
        });
        this.active.set(sessionId, { abort, done });
        return done;
    }
    dismiss(sessionId) {
        const current = this.store.getSnapshot().bySession[String(sessionId)];
        if (current === undefined || !current.open)
            return;
        this.publish(sessionId, { ...current, open: false });
    }
    async dispose() {
        this.disposed = true;
        const active = [...this.active.values()];
        for (const operation of active)
            operation.abort.abort();
        await Promise.allSettled(active.map(operation => operation.done));
    }
    async run(sessionId, signal, order) {
        this.publish(sessionId, { order, open: true, status: 'downloading', error: null });
        try {
            const query = new URLSearchParams({ sessionId, includeDescendants: 'true' });
            const route = `${SESSION_LOG_EXPORT_ROUTE}?${query.toString()}`;
            const response = await this.fetcher(route, { method: 'HEAD', signal });
            if (!response.ok) {
                const detail = await response.text().catch(() => '');
                throw new Error(`Export failed: HTTP ${response.status}${detail === '' ? '' : ` ${detail}`}`);
            }
            if (signal.aborted)
                return;
            this.save(route, sessionLogZipFilename(sessionId));
            const open = this.store.getSnapshot().bySession[String(sessionId)]?.open ?? true;
            this.publish(sessionId, { order, open, status: 'success', error: null });
        }
        catch (error) {
            if (signal.aborted)
                return;
            const open = this.store.getSnapshot().bySession[String(sessionId)]?.open ?? true;
            this.publish(sessionId, { order, open, status: 'error', error: messageOf(error) });
        }
    }
    publish(sessionId, entry) {
        this.store.update((state) => {
            state.bySession = { ...state.bySession, [String(sessionId)]: entry };
        });
    }
}
