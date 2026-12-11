import { createSnapshotStore } from "../../../../../../ported/packages/client/store/src/index.ts";
export class ModelCatalogDirectory {
    ctx;
    store = createSnapshotStore({
        value: null,
        status: 'idle',
        error: null,
    });
    reasoning = new Map();
    reasoningFor(selection) {
        return this.reasoning.get(JSON.stringify([selection.provider, selection.model]));
    }
    generation = 0;
    inflight;
    constructor(ctx) {
        this.ctx = ctx;
    }
    load() {
        const state = this.store.getSnapshot();
        if (state.status === 'ready' && state.value !== null)
            return Promise.resolve(state.value);
        if (this.inflight !== undefined)
            return this.inflight;
        const generation = this.generation;
        this.store.update((draft) => {
            draft.status = 'loading';
            draft.error = null;
        });
        const operation = this.ctx.remote.session.modelCatalog().then((response) => {
            if (!response.ok) {
                throw new Error(`${response.error.code}: ${response.error.message}`);
            }
            if (generation === this.generation) {
                for (const group of response.value.groups) {
                    for (const model of group.models) {
                        this.reasoning.set(JSON.stringify([group.id, model.id]), model.reasoning);
                    }
                }
                this.store.set({ value: response.value, status: 'ready', error: null });
            }
            return response.value;
        }).catch((error) => {
            if (generation === this.generation) {
                this.store.update((draft) => {
                    draft.status = 'error';
                    draft.error = error instanceof Error ? error.message : String(error);
                });
            }
            throw error;
        }).finally(() => {
            if (generation === this.generation && this.inflight === operation)
                this.inflight = undefined;
        });
        this.inflight = operation;
        return operation;
    }
    invalidate(clear = false) {
        this.generation += 1;
        this.inflight = undefined;
        const value = clear ? null : this.store.getSnapshot().value;
        this.store.set({ value, status: 'idle', error: null });
    }
    refresh() {
        this.invalidate();
        void this.load().catch(() => { });
    }
    resetGeneration() {
        this.reasoning.clear();
        this.invalidate(true);
        void this.load().catch(() => { });
    }
}
