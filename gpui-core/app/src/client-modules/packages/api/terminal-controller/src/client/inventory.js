export class TerminalInventory {
    load;
    state = { kind: 'unloaded' };
    items = new Map();
    pending = new Set();
    constructor(load) {
        this.load = load;
    }
    read(refresh = false) {
        if (this.state.kind === 'disposed')
            return Promise.reject(new Error('Terminal inventory disposed'));
        if (this.state.kind === 'loading')
            return this.state.promise;
        if (!refresh && this.state.kind === 'ready')
            return Promise.resolve(this.items);
        if (!refresh && this.state.kind === 'failed')
            return Promise.reject(this.state.error);
        const completed = Promise.withResolvers();
        const request = { kind: 'loading', promise: completed.promise, updates: new Map() };
        this.state = request;
        this.pending.add(completed.promise);
        void this.loadRequest(request).then(completed.resolve, completed.reject);
        void completed.promise.then(() => { this.pending.delete(completed.promise); }, () => { this.pending.delete(completed.promise); });
        return completed.promise;
    }
    async loadRequest(request) {
        try {
            const result = await this.load();
            if (this.state !== request)
                return await this.read();
            if (!result.ok)
                throw result.error;
            const items = new Map(result.value.map(info => [info.id, info]));
            if (request.roster !== undefined) {
                for (const id of items.keys())
                    if (!request.roster.has(id) && !request.updates.has(id))
                        items.delete(id);
            }
            for (const [id, info] of request.updates) {
                if (info === undefined)
                    items.delete(id);
                else
                    items.set(id, info);
            }
            this.items = items;
            this.state = { kind: 'ready' };
            return items;
        }
        catch (error) {
            if (this.state !== request)
                return this.read();
            const failure = error instanceof Error ? error : new Error('Terminal discovery failed', { cause: error });
            this.state = { kind: 'failed', error: failure };
            throw failure;
        }
    }
    update(info) {
        if (this.state.kind === 'disposed')
            return;
        this.items.set(info.id, info);
        if (this.state.kind === 'loading')
            this.state.updates.set(info.id, info);
    }
    remove(id) {
        if (this.state.kind === 'disposed')
            return;
        this.items.delete(id);
        if (this.state.kind === 'loading')
            this.state.updates.set(id, undefined);
    }
    reconcile(terminals) {
        if (this.state.kind === 'disposed')
            return;
        const listed = new Set(terminals.map(info => info.id));
        for (const id of [...this.items.keys()])
            if (!listed.has(id))
                this.remove(id);
        for (const info of terminals)
            this.update(info);
        if (this.state.kind === 'loading')
            this.state.roster = listed;
    }
    reset() {
        if (this.state.kind === 'unloaded' || this.state.kind === 'disposed')
            return undefined;
        this.state = { kind: 'unloaded' };
        return this.read();
    }
    async dispose() {
        this.state = { kind: 'disposed' };
        this.items.clear();
        await Promise.allSettled(this.pending);
    }
}
