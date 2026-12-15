import { createSnapshotStore } from "../../../../../../ported/packages/client/store/src/index.ts";
const INITIAL = {
    status: 'idle', revision: '', servers: [], saving: false, failure: undefined, probes: {},
};
export class CustomServersController {
    ctx;
    store = createSnapshotStore(INITIAL);
    stream;
    following;
    disposed = false;
    probing = new Map();
    constructor(ctx) {
        this.ctx = ctx;
    }
    async dispose() {
        this.disposed = true;
        for (const controller of this.probing.values())
            controller.abort();
        await this.stream?.dispose();
        await this.following;
    }
    face() {
        return {
            hooks: { customServers: this.store },
            ensure: () => { if (this.state().status === 'idle')
                this.follow(); },
            retry: () => { if (this.state().status === 'error')
                this.follow(); },
            save: (draft, id) => this.save(draft, id),
            remove: (id) => { void this.change(() => this.ctx.remote.connectors.removeServer(id, this.state().revision)); },
            setEnabled: (id, enabled) => {
                void this.change(() => this.ctx.remote.connectors.setServerEnabled(id, enabled, this.state().revision));
            },
            probe: (name) => { void this.probe(name); },
            dismissFailure: () => { this.patch({ failure: undefined }); },
        };
    }
    state() {
        return this.store.getSnapshot();
    }
    follow() {
        const stream = this.ctx.remote.$stream({
            name: 'Custom MCP servers',
            open: signal => this.ctx.remote.connectors.watchServers(signal),
            ended: () => new Error('Custom MCP servers stream ended'),
        });
        this.stream = stream;
        this.patch({ status: 'loading' });
        this.following = this.observe(stream);
    }
    async observe(stream) {
        try {
            for await (const item of stream) {
                const list = item.value;
                this.patch(list.available
                    ? { status: 'ready', revision: list.revision, servers: list.servers }
                    : { status: 'unavailable', revision: '', servers: [] });
                item.accept();
            }
        }
        catch (error) {
            this.patch({ status: 'error' });
            this.ctx.logger.warn('custom MCP servers stream failed: %s', error);
        }
    }
    async save(draft, id) {
        this.patch({ saving: true, failure: undefined });
        try {
            return await this.change(() => this.ctx.remote.connectors.saveServer(draft, this.state().revision, id));
        }
        finally {
            this.patch({ saving: false });
        }
    }
    async change(call) {
        const answer = await call();
        if (this.disposed)
            return false;
        if (answer.ok)
            return true;
        const conflict = answer.error.code === 'connectors/conflict';
        this.patch({ failure: { kind: conflict ? 'conflict' : 'refused', message: answer.error.message } });
        if (conflict)
            this.stream?.restart();
        return false;
    }
    async probe(name) {
        this.probing.get(name)?.abort();
        const controller = new AbortController();
        this.probing.set(name, controller);
        this.patchProbe(name, { status: 'running' });
        const answer = await this.ctx.remote.mcpManager.probe(name, controller.signal);
        if (this.disposed || this.probing.get(name) !== controller)
            return;
        this.probing.delete(name);
        if (!answer.ok) {
            this.patchProbe(name, { status: 'failed', message: answer.error.message });
            return;
        }
        const result = answer.value;
        this.patchProbe(name, result.ok
            ? { status: 'passed', tools: result.toolNames.length, truncated: result.truncated }
            : { status: 'failed', message: result.message });
    }
    patchProbe(name, probe) {
        this.patch({ probes: { ...this.state().probes, [name]: probe } });
    }
    patch(change) {
        this.store.set({ ...this.state(), ...change });
    }
}
