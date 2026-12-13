import { createSnapshotStore } from "../../../../../../ported/packages/client/store/src/index.ts";
export class PermissionController {
    remote;
    locale;
    windowsProvider;
    state = createSnapshotStore({
        windowsProvider: { value: null, busy: false, error: null },
        system: { value: null, busy: false, error: null },
        applications: { value: null, busy: false, error: null },
        icons: { value: null, busy: false, error: null },
        busy: false, changing: false, toast: null,
    });
    tail = Promise.resolve();
    reads = Promise.resolve();
    closed = false;
    epoch = 0;
    sequence = 0;
    constructor(remote, locale, windowsProvider) {
        this.remote = remote;
        this.locale = locale;
        this.windowsProvider = windowsProvider;
    }
    face() {
        return {
            hooks: { cuaPermissions: this.state },
            refresh: () => { this.enqueue(); },
            request: (permission) => {
                this.enqueue(() => this.remote.requestPermission(permission, this.locale()), 'requested');
            },
            openSettings: (permission) => {
                this.enqueue(() => this.remote.openSettings(permission, this.locale()), 'opened');
            },
            revoke: (id) => { this.enqueue(() => this.remote.revoke(id), 'revoked'); },
            retryApproval: (id) => { this.enqueue(() => this.remote.retryApproval(id), 'retryAllowed'); },
            dismissToast: () => { if (!this.closed)
                this.state.update((state) => { state.toast = null; }); },
        };
    }
    setChanging(changing) {
        if (this.closed || changing === this.state.getSnapshot().changing)
            return;
        this.epoch++;
        this.state.update((state) => {
            state.changing = changing;
            state.busy = true;
            state.windowsProvider.busy = false;
            for (const key of ['system', 'applications', 'icons'])
                state[key].busy = true;
        });
        if (!changing)
            this.enqueue();
    }
    async dispose() { this.closed = true; await this.tail; await this.reads; }
    enqueue(action, kind) {
        if (this.closed || this.state.getSnapshot().changing)
            return;
        const epoch = this.epoch;
        const current = () => !this.closed && epoch === this.epoch;
        const sequence = ++this.sequence;
        this.state.update((state) => {
            state.busy = true;
            state.windowsProvider.busy = false;
            for (const key of ['system', 'applications', 'icons'])
                state[key].busy = true;
        });
        this.tail = this.tail.then(async () => {
            if (!current())
                return;
            try {
                if (action) {
                    const result = await action();
                    if (!result.ok)
                        throw result.error;
                }
                if (!current())
                    return;
                if (kind)
                    this.state.update((state) => { state.toast = { id: sequence, kind }; });
            }
            catch (error) {
                if (!current())
                    return;
                const message = error instanceof Error ? error.message : String(error);
                this.state.update((state) => { state.toast = { id: sequence, kind: 'failed', message }; });
            }
            const latest = () => current() && this.sequence === sequence;
            const refresh = Promise.all([
                this.read('system', this.remote.systemStatus, latest).then(async () => {
                    if (latest() && this.state.getSnapshot().system.value === null) {
                        this.state.update((state) => { state.windowsProvider.busy = true; });
                        await this.read('windowsProvider', this.windowsProvider, latest);
                    }
                }),
                this.read('applications', this.remote.applications, latest),
                this.read('icons', this.remote.applicationIcons, latest),
            ]).then(() => {
                if (latest())
                    this.state.update((state) => { state.busy = false; });
            });
            this.reads = Promise.all([this.reads, refresh]).then(() => { });
        });
    }
    async read(key, read, current) {
        if (!current())
            return;
        try {
            const result = await read();
            if (!current())
                return;
            if (!result.ok)
                throw result.error;
            this.state.update((state) => { state[key].value = result.value; state[key].error = null; state[key].busy = false; });
        }
        catch (error) {
            if (!current())
                return;
            this.state.update((state) => {
                state[key].error = error instanceof Error ? error.message : String(error);
                state[key].busy = false;
            });
        }
    }
}
