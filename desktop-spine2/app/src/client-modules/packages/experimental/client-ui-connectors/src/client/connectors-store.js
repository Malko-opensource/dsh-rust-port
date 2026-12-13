import { createSnapshotStore } from "../../../../../../ported/packages/client/store/src/index.ts";
import { CONNECTORS } from "../../../../../../ported/packages/experimental/client-ui-connectors/src/client/connectors.ts";
export class ConnectorsController {
    ctx;
    store = createSnapshotStore({
        status: 'idle', connectors: {}, busy: [], failed: null,
    });
    read = 0;
    disposed = false;
    constructor(ctx) {
        this.ctx = ctx;
    }
    dispose() {
        this.disposed = true;
    }
    face(version) {
        return {
            hooks: { connectors: this.store },
            version,
            ensure: () => { if (this.store.getSnapshot().status === 'idle')
                void this.load(); },
            retry: () => { void this.load(); },
            setEnabled: (packageName, enabled) => { void this.setEnabled(packageName, enabled); },
        };
    }
    changed() {
        if (this.store.getSnapshot().status !== 'idle')
            void this.load();
    }
    async load() {
        const read = ++this.read;
        if (this.store.getSnapshot().status !== 'ready')
            this.patch({ status: 'loading' });
        const answer = await this.ctx.remote.pluginManager.listBundles();
        if (this.disposed || read !== this.read)
            return;
        if (!answer.ok) {
            this.patch({ status: 'error' });
            return;
        }
        const bundles = new Map(answer.value.map(bundle => [bundle.name, bundle]));
        this.patch({
            status: 'ready',
            connectors: Object.fromEntries(CONNECTORS.map(connector => [connector.packageName, statusOf(bundles.get(connector.packageName))])),
        });
    }
    async setEnabled(packageName, enabled) {
        this.patch({ busy: [...this.store.getSnapshot().busy, packageName], failed: null });
        const answer = await this.ctx.remote.pluginManager.setBundleEnabled(packageName, enabled);
        if (this.disposed)
            return;
        if (!answer.ok || answer.value.application === 'failed')
            this.patch({ failed: packageName });
        await this.load();
        if (this.disposed)
            return;
        this.patch({ busy: this.store.getSnapshot().busy.filter(name => name !== packageName) });
    }
    patch(change) {
        this.store.set({ ...this.store.getSnapshot(), ...change });
    }
}
function statusOf(bundle) {
    if (bundle?.installed !== true)
        return 'missing';
    return bundle.enabled ? 'enabled' : 'installed';
}
