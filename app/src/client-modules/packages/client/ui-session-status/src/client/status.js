import { Service } from "../../../../../../ported/vendor/cordis/src/index.js";
import { notifySubscribers } from "../../../../../../ported/packages/client/store/src/index.ts";
import { SessionReadModel } from "./model.js";
export class UiSessionStatus extends Service {
    sessions;
    pendingInteractions;
    running = new Map();
    statusSnapshot = new Map();
    viewedBinding;
    viewedOpenState;
    releaseViewed = () => { };
    statusListeners = new Set();
    reading;
    readingReady;
    constructor(ctx, sessions, pendingInteractions) {
        super(ctx, 'uiSession.sessionStatus');
        this.sessions = sessions;
        this.pendingInteractions = pendingInteractions;
        const reading = new SessionReadModel(ctx.remote.sessionStatus);
        this.reading = reading;
        this.readingReady = {
            getSnapshot: () => reading.state.getSnapshot().ready,
            subscribe: listener => reading.state.subscribe(listener),
        };
        ctx.effect(() => {
            const disposeStatus = sessions.list.subscribe(() => { this.reconcileStatus(); });
            const disposeRemoteStatus = ctx.remote.$on('api-session/status', (sessionId, running) => {
                this.observeRunning(sessionId, running);
            });
            const disposePending = pendingInteractions.subscribe(() => { this.publishStatus(); });
            const disposeReading = reading.state.subscribe(() => { this.publishStatus(); });
            const disposeView = watchViewVisibility(() => { this.publishStatus(); });
            this.reconcileStatus();
            return () => {
                disposeStatus();
                disposeRemoteStatus();
                disposePending();
                disposeReading();
                disposeView();
                this.releaseViewed();
            };
        }, 'session-status: Session status table');
    }
    getSnapshot = () => this.statusSnapshot;
    subscribe = (listener) => {
        this.statusListeners.add(listener);
        return () => { this.statusListeners.delete(listener); };
    };
    async mark(sessionId, unread) {
        await this.reading.mark(sessionId, unread);
    }
    observeRunning(sessionId, running) {
        this.running.set(sessionId, running);
        this.publishStatus();
    }
    reconcileStatus() {
        const list = this.sessions.list.getSnapshot();
        const present = new Set(Object.keys(list.byId));
        for (const id of list.ids) {
            const row = list.byId[id];
            const previous = this.running.get(id);
            if (previous === undefined)
                this.running.set(id, row.running);
            else if (previous !== row.running)
                this.observeRunning(id, row.running);
        }
        if (list.phase === 'ready') {
            for (const id of this.running.keys()) {
                if (present.has(id))
                    continue;
                this.running.delete(id);
            }
        }
        this.followMainView(list);
        this.publishStatus();
    }
    followMainView(list) {
        const id = Object.values(list.byId).find(row => (row.retainedBy.mainView ?? 0) > 0)?.id;
        const binding = id === undefined ? undefined : this.sessions.binding(id);
        if (binding === this.viewedBinding)
            return;
        this.releaseViewed();
        this.viewedBinding = binding;
        this.viewedOpenState = binding?.session.getSnapshot().openState;
        this.releaseViewed = binding?.session.subscribe(() => {
            const openState = binding.session.getSnapshot().openState;
            if (openState === this.viewedOpenState)
                return;
            this.viewedOpenState = openState;
            this.publishStatus();
        }) ?? (() => { });
    }
    publishStatus() {
        const pending = this.pendingInteractions.getSnapshot();
        const reading = this.reading.state.getSnapshot().items;
        const list = this.sessions.list.getSnapshot();
        const viewing = viewVisible() && this.viewedOpenState === 'open' ? this.viewedBinding?.sessionId : undefined;
        const ids = new Set([
            ...Object.keys(list.byId),
            ...this.running.keys(),
            ...pending.keys(),
            ...Object.keys(reading),
        ]);
        const next = new Map();
        for (const id of ids) {
            const record = reading[id];
            const unread = record !== undefined
                && (record.manualUnread || (id !== viewing && record.completedTurn > record.readTurn));
            next.set(id, {
                running: this.running.get(id),
                pendingInteraction: pending.get(id),
                completionUnread: unread,
                completionFailed: unread && record.failed,
            });
        }
        if (sameSessionStatus(this.statusSnapshot, next))
            return;
        this.statusSnapshot = next;
        notifySubscribers(this.statusListeners, '[session-status] Session status');
    }
}
function viewVisible() {
    return typeof document !== 'undefined' && document.visibilityState === 'visible' && document.hasFocus();
}
function watchViewVisibility(changed) {
    if (typeof document === 'undefined')
        return () => { };
    document.addEventListener('visibilitychange', changed);
    window.addEventListener('focus', changed);
    window.addEventListener('blur', changed);
    return () => {
        document.removeEventListener('visibilitychange', changed);
        window.removeEventListener('focus', changed);
        window.removeEventListener('blur', changed);
    };
}
function sameSessionStatus(left, right) {
    if (left.size !== right.size)
        return false;
    for (const [id, status] of left) {
        const candidate = right.get(id);
        if (candidate === undefined
            || candidate.running !== status.running
            || candidate.pendingInteraction !== status.pendingInteraction
            || candidate.completionUnread !== status.completionUnread
            || candidate.completionFailed !== status.completionFailed)
            return false;
    }
    return true;
}
