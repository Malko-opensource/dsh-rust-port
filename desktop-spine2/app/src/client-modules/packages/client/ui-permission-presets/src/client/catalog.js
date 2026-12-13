import { createSnapshotStore } from "../../../../../../ported/packages/client/store/src/index.ts";
export class PermissionCatalogDirectory {
    ctx;
    store = createSnapshotStore({
        value: null,
    });
    invalidations = createSnapshotStore({ count: 0 });
    connection;
    stopCatalog;
    stopGeneration;
    generationId;
    initialized = false;
    epoch = 0;
    pending;
    failure = new Error('permission catalog has no complete value');
    disposed = false;
    constructor(ctx) {
        this.ctx = ctx;
        this.connection = ctx.get('connection');
        this.stopCatalog = ctx.remote.$on('permission-presets/catalog-changed', () => {
            this.invalidate();
            this.refresh();
        });
        this.stopGeneration = this.connection.generation.subscribe(() => {
            this.syncGeneration();
        });
        this.syncGeneration();
    }
    invalidate() {
        this.invalidations.set({ count: this.invalidations.getSnapshot().count + 1 });
    }
    refresh() {
        if (this.disposed)
            return;
        const generationId = this.connection.generation.getSnapshot()?.id;
        if (generationId === undefined)
            return;
        if (generationId !== this.generationId) {
            this.syncGeneration();
            return;
        }
        this.startRead(generationId);
    }
    async load() {
        if (this.pending === undefined && this.store.getSnapshot().value === null)
            this.refresh();
        while (!this.disposed) {
            const generationId = this.connection.generation.getSnapshot()?.id;
            if (generationId === undefined) {
                throw new Error('permission catalog has no active Host connection');
            }
            if (generationId !== this.generationId)
                this.syncGeneration();
            const pending = this.pending;
            if (pending !== undefined) {
                await pending;
                continue;
            }
            const state = this.store.getSnapshot();
            if (state.value !== null)
                return state.value;
            throw this.failure;
        }
        throw new Error('permission catalog directory is disposed');
    }
    dispose() {
        if (this.disposed)
            return;
        this.disposed = true;
        ++this.epoch;
        this.pending = undefined;
        this.stopGeneration();
        this.stopCatalog();
    }
    syncGeneration() {
        if (this.disposed)
            return;
        const generationId = this.connection.generation.getSnapshot()?.id;
        if (this.initialized && generationId === this.generationId)
            return;
        if (this.initialized)
            this.invalidate();
        this.initialized = true;
        this.generationId = generationId;
        ++this.epoch;
        this.pending = undefined;
        this.failure = new Error('permission catalog has no complete value');
        this.store.set({ value: null });
        if (generationId !== undefined)
            this.startRead(generationId);
    }
    startRead(generationId) {
        const epoch = ++this.epoch;
        this.failure = new Error('permission catalog has no complete value');
        const operation = this.ctx.remote.permissionPresets.catalog()
            .then((result) => {
            if (!result.ok)
                throw new Error(`${result.error.code}: ${result.error.message}`);
            if (!this.accepts(epoch, generationId))
                return;
            this.store.set({ value: result.value });
        })
            .catch((error) => {
            if (!this.accepts(epoch, generationId))
                return;
            this.failure = error instanceof Error ? error : new Error(String(error));
            this.store.set({ value: null });
        })
            .finally(() => {
            if (this.pending === operation)
                this.pending = undefined;
        });
        this.pending = operation;
    }
    accepts(epoch, generationId) {
        return !this.disposed
            && epoch === this.epoch
            && generationId === this.generationId
            && this.connection.generation.getSnapshot()?.id === generationId;
    }
}
