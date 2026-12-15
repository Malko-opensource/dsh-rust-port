import { createSnapshotStore } from "../../../../../../ported/packages/client/store/src/index.ts";
export class LoginLinkController {
    remote;
    write;
    accessAddress;
    canCopyCredential;
    store = createSnapshotStore({ url: null, phase: 'loading', copied: false, notice: null, sequence: 0 });
    live = true;
    loading;
    copying;
    readGeneration = 0;
    warningGeneration = 0;
    pending = new Set();
    constructor(remote, write, accessAddress, canCopyCredential) {
        this.remote = remote;
        this.write = write;
        this.accessAddress = accessAddress;
        this.canCopyCredential = canCopyCredential;
    }
    inject() {
        return {
            copyLink: () => { void this.copy(); },
            reloadLink: () => { void this.load(); },
            dismissCopyNotice: (sequence) => {
                if (this.store.getSnapshot().sequence === sequence)
                    this.store.update((state) => { state.notice = null; });
            },
            hooks: { loginLink: this.store },
        };
    }
    load() {
        if (!this.live || !this.canCopyCredential())
            return Promise.resolve();
        if (this.copying !== undefined)
            return this.track(this.copying.then(() => this.load()));
        if (this.loading !== undefined)
            return this.loading;
        const previousUrl = this.store.getSnapshot().url;
        this.store.update((state) => { state.phase = 'loading'; state.url = null; state.notice = null; });
        const generation = this.readGeneration;
        this.loading = this.track(this.read(previousUrl, generation).finally(() => {
            if (this.readGeneration === generation)
                this.loading = undefined;
        }));
        return this.loading;
    }
    invalidate() {
        this.readGeneration += 1;
        this.warningGeneration += 1;
        this.loading = undefined;
        this.store.update((state) => {
            state.url = null;
            state.copied = false;
            state.notice = null;
            state.phase = this.copying === undefined ? 'ready' : 'copying';
        });
    }
    resetCopyWarning() {
        this.warningGeneration += 1;
        this.store.update((state) => { state.copied = false; });
    }
    copy() {
        if (!this.live)
            return Promise.resolve();
        if (this.copying !== undefined)
            return this.copying;
        const credentialUrl = this.canCopyCredential() ? this.store.getSnapshot().url : null;
        const url = credentialUrl ?? this.accessAddress();
        if (url === null)
            return Promise.resolve();
        const warningGeneration = this.warningGeneration;
        const completion = Promise.withResolvers();
        this.copying = this.track(completion.promise.finally(() => { this.copying = undefined; }));
        this.store.update((state) => { state.phase = 'copying'; state.notice = null; });
        void this.writeLink(url, credentialUrl !== null, warningGeneration).then(completion.resolve, completion.reject);
        return this.copying;
    }
    async dispose() {
        this.live = false;
        this.store.update((state) => { state.url = null; state.notice = null; state.copied = false; });
        await Promise.all(this.pending);
    }
    track(operation) {
        this.pending.add(operation);
        void operation.finally(() => { this.pending.delete(operation); });
        return operation;
    }
    async writeLink(url, credential, warningGeneration) {
        let copied;
        try {
            copied = await this.write(url);
        }
        catch (_clipboardFailure) {
            copied = false;
        }
        if (!this.active())
            return;
        this.store.update((state) => {
            state.phase = 'ready';
            state.copied ||= copied && credential && state.url === url && this.warningGeneration === warningGeneration;
            state.notice = copied ? 'linkCopied' : 'copyFailed';
            state.sequence += 1;
        });
    }
    async read(previousUrl, generation) {
        try {
            const result = await this.remote.loginUrl();
            if (!this.live || this.readGeneration !== generation)
                return;
            this.store.update((state) => {
                state.url = result.ok ? result.value : null;
                state.phase = this.copying !== undefined ? 'copying' : result.ok ? 'ready' : 'error';
                if (state.url !== previousUrl)
                    state.copied = false;
            });
        }
        catch (_requestFailure) {
            if (this.live && this.readGeneration === generation)
                this.store.update((state) => {
                    state.phase = this.copying !== undefined ? 'copying' : 'error';
                    state.copied = false;
                });
        }
    }
    active() { return this.live; }
}
