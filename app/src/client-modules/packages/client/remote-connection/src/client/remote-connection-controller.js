import { createSnapshotStore } from "../../../../../../ported/packages/client/store/src/index.ts";
export class RemoteConnectionController {
    remote;
    store = createSnapshotStore({
        deployment: null, phase: 'loading', ticket: null, error: null, remainingSeconds: 0, retainDetails: false,
    });
    pending = new Set();
    timer;
    expiryTimer;
    generation = 0;
    deadline = 0;
    live = true;
    constructor(remote) {
        this.remote = remote;
    }
    inject() {
        return {
            create: () => { void this.create(); },
            cancel: () => { void this.cancel(); },
            reload: () => { void this.load(); },
            hooks: { remoteConnection: this.store },
        };
    }
    async reconnect() {
        this.store.update((state) => { state.deployment = null; });
        if (this.busy())
            await Promise.all(this.pending);
        await this.load();
    }
    load() {
        if (!this.live || this.busy())
            return Promise.resolve();
        const generation = this.begin();
        this.store.update((state) => { state.retainDetails = state.phase === 'pending'; state.phase = 'loading'; state.error = null; });
        return this.track(this.read(generation));
    }
    create() {
        const deployment = this.store.getSnapshot().deployment;
        if (!this.live || this.busy() || deployment?.availability !== 'available')
            return Promise.resolve();
        const generation = this.begin();
        this.store.update((state) => { state.retainDetails = state.phase === 'pending'; state.phase = 'creating'; state.ticket = null; state.error = null; });
        return this.track(this.runCreate(generation, deployment.pollIntervalMs));
    }
    cancel() {
        const ticket = this.store.getSnapshot().ticket;
        if (!this.live || this.busy() || ticket === null)
            return Promise.resolve();
        const generation = this.begin();
        this.store.update((state) => { state.retainDetails = state.phase === 'pending'; state.phase = 'cancelling'; state.error = null; });
        return this.track(this.runCancel(generation, ticket));
    }
    async dispose() {
        this.live = false;
        this.begin();
        this.store.update((state) => { state.ticket = null; state.retainDetails = false; });
        await Promise.all(this.pending);
    }
    busy() {
        return ['creating', 'cancelling'].includes(this.store.getSnapshot().phase);
    }
    begin() {
        clearTimeout(this.timer);
        clearTimeout(this.expiryTimer);
        this.timer = undefined;
        this.expiryTimer = undefined;
        return ++this.generation;
    }
    current(generation) { return this.live && generation === this.generation; }
    track(operation) {
        this.pending.add(operation);
        void operation.finally(() => { this.pending.delete(operation); });
        return operation;
    }
    fail(generation, error) {
        if (this.current(generation))
            this.store.update((state) => { state.phase = 'error'; state.error = error; state.retainDetails = false; });
    }
    async runCreate(generation, pollIntervalMs) {
        try {
            const result = await this.remote.create();
            if (!this.current(generation))
                return;
            if (!result.ok) {
                this.fail(generation, 'createFailed');
                return;
            }
            this.deadline = performance.now() + result.value.lifetimeMs;
            this.store.update((state) => { state.ticket = result.value; state.phase = 'pending'; state.remainingSeconds = this.remainingSeconds(); state.retainDetails = false; });
            this.schedule(generation, pollIntervalMs);
        }
        catch (_requestFailure) {
            this.fail(generation, 'createFailed');
        }
    }
    async runCancel(generation, ticket) {
        try {
            const result = await this.remote.cancel(ticket.id);
            if (!this.current(generation))
                return;
            if (!result.ok) {
                this.fail(generation, 'cancelFailed');
                return;
            }
            this.store.update((state) => { state.ticket = null; state.phase = result.value === 'none' ? 'replaced' : result.value; state.retainDetails = false; });
        }
        catch (_requestFailure) {
            this.fail(generation, 'cancelFailed');
        }
    }
    async read(generation) {
        const ticket = this.store.getSnapshot().ticket;
        try {
            const result = await this.remote.status(ticket?.id ?? null);
            if (!this.current(generation))
                return;
            if (!result.ok) {
                this.fail(generation, ticket === null ? 'loadFailed' : 'statusFailed');
                return;
            }
            this.store.update((state) => {
                state.deployment = result.value;
                state.remainingSeconds = this.remainingSeconds();
                state.error = null;
                state.retainDetails = false;
                state.phase = ticket === null ? 'ready' : result.value.ticket === 'none' ? 'replaced' : result.value.ticket;
                if (state.phase !== 'pending' || result.value.availability !== 'available')
                    state.ticket = null;
            });
            const currentTicket = this.store.getSnapshot().ticket;
            if (currentTicket === null)
                this.begin();
            else
                this.schedule(generation, result.value.pollIntervalMs);
        }
        catch (_requestFailure) {
            this.fail(generation, ticket === null ? 'loadFailed' : 'statusFailed');
        }
    }
    remainingSeconds() { return Math.max(0, Math.ceil((this.deadline - performance.now()) / 1000)); }
    schedule(generation, pollIntervalMs) {
        const remaining = this.deadline - performance.now();
        if (remaining <= 0) {
            this.store.update((state) => { state.ticket = null; state.phase = 'expired'; state.remainingSeconds = 0; state.retainDetails = false; });
            return;
        }
        this.expiryTimer ??= setTimeout(() => {
            this.begin();
            this.store.update((state) => { state.ticket = null; state.phase = 'expired'; state.remainingSeconds = 0; state.retainDetails = false; });
        }, remaining);
        this.timer = setTimeout(() => {
            this.timer = undefined;
            void this.track(this.read(generation));
        }, Math.min(pollIntervalMs, remaining));
    }
}
