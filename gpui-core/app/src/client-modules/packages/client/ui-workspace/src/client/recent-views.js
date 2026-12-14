export class RecentSessionViews {
    sessions;
    workspaces;
    status;
    limit;
    order = [];
    current;
    held = new Map();
    syncing = false;
    requests = 0;
    constructor(sessions, workspaces, status, limit) {
        this.sessions = sessions;
        this.workspaces = workspaces;
        this.status = status;
        this.limit = limit;
    }
    show(sessionId) {
        const previous = this.current;
        if (previous !== undefined && previous !== sessionId) {
            this.order = [previous, ...this.order.filter(id => id !== previous)];
        }
        if (sessionId !== undefined)
            this.order = this.order.filter(id => id !== sessionId);
        this.current = sessionId;
        this.sync();
    }
    start() {
        const sync = () => { this.sync(); };
        const stops = [
            this.sessions.list.subscribe(sync),
            this.workspaces.list.subscribe(sync),
            this.status.subscribe(sync),
            this.limit.subscribe(sync),
        ];
        return () => {
            for (const stop of stops)
                stop();
            this.order = [];
            this.current = undefined;
            this.sync();
        };
    }
    sync() {
        this.requests++;
        if (this.syncing)
            return;
        this.syncing = true;
        try {
            let handled;
            do {
                handled = this.requests;
                this.order = this.selected();
                const wanted = new Set(this.order);
                for (const sessionId of this.order) {
                    if (!this.held.has(sessionId))
                        this.acquire(sessionId);
                }
                for (const [sessionId, reference] of [...this.held]) {
                    if (wanted.has(sessionId))
                        continue;
                    this.held.delete(sessionId);
                    reference.release();
                }
            } while (this.requests !== handled);
        }
        finally {
            this.syncing = false;
        }
    }
    selected() {
        const { byId } = this.sessions.list.getSnapshot();
        const workspaces = this.workspaces.list.getSnapshot();
        const status = this.status.getSnapshot();
        const eligible = this.order.filter(id => id !== this.current && isEligible(id, byId, workspaces));
        const counted = eligible.filter(id => !needsAttention(id, byId, status) && (byId[id]?.retainedBy.mainView ?? 0) === 0);
        const countedIds = new Set(counted);
        const pinned = new Set(workspaces.pinnedSessionIds);
        const kept = new Set([
            ...counted.filter(id => pinned.has(id)),
            ...counted.filter(id => !pinned.has(id)),
        ].slice(0, this.limit.getSnapshot() ?? Number.POSITIVE_INFINITY));
        return eligible.filter(id => kept.has(id) || !countedIds.has(id));
    }
    acquire(sessionId) {
        const target = this.sessions.subagentAddress(sessionId) ?? sessionId;
        try {
            this.held.set(sessionId, this.sessions.retain(target, { source: 'recentViews' }));
        }
        catch (error) {
            console.warn('recent Session view retention failed:', error);
            this.order = this.order.filter(id => id !== sessionId);
            this.requests++;
        }
    }
}
function isEligible(sessionId, byId, workspaces) {
    const row = byId[sessionId];
    return row !== undefined && !row.blank && !workspaces.archivedSessionIds.includes(sessionId);
}
function needsAttention(sessionId, byId, status) {
    const current = status.get(sessionId);
    return byId[sessionId]?.running === true || current?.running === true
        || current?.pendingInteraction !== undefined || current?.completionUnread === true;
}
