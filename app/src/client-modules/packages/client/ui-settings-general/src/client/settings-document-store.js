import { createSnapshotStore } from "../../../../../../ported/packages/client/store/src/index.ts";
export class SettingsDocumentStore {
    ctx;
    describeFace;
    store = createSnapshotStore({
        status: 'idle', opening: false, error: null,
    });
    following;
    constructor(ctx, describeFace) {
        this.ctx = ctx;
        this.describeFace = describeFace;
    }
    async load() {
        this.following ??= this.describeFace.subscribe(() => { this.derive(); });
        this.store.update((state) => {
            state.status = 'loading';
            state.error = null;
        });
        await this.describeFace.ensure();
        this.derive();
    }
    async open() {
        const current = this.store.getSnapshot();
        if (current.status !== 'ready' || current.opening)
            return;
        this.store.update((state) => {
            state.opening = true;
            state.error = null;
        });
        try {
            const result = await this.ctx.remote.settings.openSettingsDocument();
            if (!result.ok) {
                const { message } = result.error;
                this.store.update((state) => { state.error = message; });
            }
        }
        finally {
            this.store.update((state) => { state.opening = false; });
        }
    }
    dispose() {
        this.following?.();
        this.following = undefined;
    }
    derive() {
        const mirrored = this.describeFace.getSnapshot();
        if (mirrored.view === undefined) {
            if (mirrored.error !== null) {
                this.store.update((state) => {
                    state.status = 'unavailable';
                    state.error = mirrored.error;
                });
            }
            return;
        }
        const { hasDocument } = mirrored.view;
        this.store.update((state) => {
            state.status = hasDocument ? 'ready' : 'unavailable';
            state.error = null;
        });
    }
}
