import { createSnapshotStore } from "../../../../../../ported/packages/client/store/src/index.ts";
const LOOPBACK_HOSTS = new Set(['127.0.0.1', 'localhost', '[::1]']);
export function openAuthorizationPage(url) {
    if (url === undefined || !URL.canParse(url))
        return;
    const parsed = new URL(url);
    if (parsed.protocol === 'https:' || (parsed.protocol === 'http:' && LOOPBACK_HOSTS.has(parsed.hostname))) {
        window.open(url, '_blank', 'noopener,noreferrer');
    }
}
export class BrowserAccounts {
    ctx;
    state = createSnapshotStore({
        accounts: new Map(), linked: true, notice: undefined,
    });
    followed = new Map();
    seq = 0;
    disposed = false;
    stream;
    observing;
    constructor(ctx, remote) {
        this.ctx = ctx;
        this.stream = ctx.remote.$stream({
            name: 'Connector accounts', open: signal => remote.watch(signal),
            ended: () => new Error('Connector accounts stream ended'),
            carrierFailed: () => { this.patch({ linked: false }); },
        });
        this.observing = this.observe();
    }
    follow(key, id) {
        if (this.disposed)
            return;
        this.followed.set(key, { id, opened: new Set() });
        const entry = this.state.getSnapshot().accounts.get(key);
        if (entry !== undefined)
            this.track(entry);
    }
    failed() {
        this.notify({ kind: 'action-failed' });
    }
    dismissNotice() {
        this.patch({ notice: undefined });
    }
    async dispose() {
        this.disposed = true;
        await this.stream.dispose();
        await this.observing;
    }
    async observe() {
        try {
            for await (const item of this.stream) {
                if (this.disposed)
                    return;
                this.show(item.value.accounts);
                item.accept();
            }
        }
        catch (error) {
            if (this.disposed)
                return;
            this.patch({ linked: false });
            this.ctx.logger.warn('connector accounts stream failed; reload the page to reconnect: %s', error);
        }
    }
    show(entries) {
        const accounts = new Map(entries.map(entry => [entry.key, entry]));
        for (const key of [...this.followed.keys()])
            if (!accounts.has(key))
                this.followed.delete(key);
        this.patch({ accounts, linked: true });
        for (const entry of entries)
            this.track(entry);
    }
    track(entry) {
        const followed = this.followed.get(entry.key);
        if (followed === undefined)
            return;
        const url = entry.operation?.id === followed.id ? entry.operation.authorizationUrl : undefined;
        if (url !== undefined && !followed.opened.has(url)) {
            followed.opened.add(url);
            openAuthorizationPage(url);
        }
        const result = entry.result;
        if (result?.id !== followed.id)
            return;
        this.followed.delete(entry.key);
        if (result.notice !== undefined)
            this.notify({ kind: 'succeeded', text: result.notice });
    }
    notify(notice) {
        if (this.disposed)
            return;
        this.seq += 1;
        const next = { ...notice, seq: this.seq };
        this.patch({ notice: next });
    }
    patch(change) {
        this.state.set({ ...this.state.getSnapshot(), ...change });
    }
}
