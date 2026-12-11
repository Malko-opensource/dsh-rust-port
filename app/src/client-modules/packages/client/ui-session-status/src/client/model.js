import { createSnapshotStore } from "../../../../../../ported/packages/client/store/src/index.ts";
export class SessionReadModel {
    remote;
    state = createSnapshotStore({ items: {}, ready: false }, { flush: 'sync' });
    constructor(remote) {
        this.remote = remote;
    }
    replace(items) {
        this.state.set({ items: Object.fromEntries(items.map(item => [item.sessionId, item])), ready: true });
    }
    accept(item) {
        const snapshot = this.state.getSnapshot();
        this.state.set({ ...snapshot, items: { ...snapshot.items, [item.sessionId]: item } });
    }
    disconnected() {
        this.state.set({ ...this.state.getSnapshot(), ready: false });
    }
    async mark(sessionId, unread) {
        const throughTurn = this.state.getSnapshot().items[sessionId]?.completedTurn ?? 0;
        await this.send(sessionId, unread ? { type: 'unread' } : { type: 'read', throughTurn });
    }
    async acknowledge(sessionId, throughTurn, clearManual) {
        await this.send(sessionId, { type: clearManual ? 'read' : 'acknowledge', throughTurn });
    }
    async send(sessionId, action) {
        const snapshot = this.state.getSnapshot();
        if (!snapshot.ready)
            throw new Error('Reading state is unavailable. Reload the page to reconnect.');
        const result = await this.remote.mark(sessionId, action);
        if (!result.ok)
            throw result.error;
    }
}
