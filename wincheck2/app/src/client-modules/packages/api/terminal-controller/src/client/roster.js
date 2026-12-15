import { RemoteStreamCarrierError } from "../../../../../../gateway/client/index.js";
export class TerminalRosters {
    gateway;
    remote;
    received;
    failed;
    entries = new Map();
    stopping = new Set();
    constructor(gateway, remote, received, failed) {
        this.gateway = gateway;
        this.remote = remote;
        this.received = received;
        this.failed = failed;
    }
    watch(sessionId, listener) {
        let entry = this.entries.get(sessionId);
        if (entry === undefined || entry.stopped) {
            entry = { listeners: new Set(), latest: undefined, stopped: false, dispose: undefined };
            this.entries.set(sessionId, entry);
        }
        if (entry.dispose === undefined)
            this.open(sessionId, entry);
        entry.listeners.add(listener);
        if (entry.latest !== undefined)
            this.notify(listener, entry.latest);
        const owned = entry;
        let released = false;
        return () => {
            if (released)
                return;
            released = true;
            owned.listeners.delete(listener);
            if (owned.listeners.size > 0)
                return;
            if (this.entries.get(sessionId) === owned)
                this.entries.delete(sessionId);
            this.stop(owned);
        };
    }
    resume() {
        for (const [sessionId, entry] of this.entries) {
            if (entry.dispose === undefined)
                this.open(sessionId, entry);
        }
    }
    async dispose() {
        for (const entry of this.entries.values())
            this.stop(entry);
        this.entries.clear();
        await Promise.all(this.stopping);
    }
    open(sessionId, entry) {
        const name = `terminal roster ${String(sessionId)}`;
        const stream = this.gateway.$stream({
            name,
            open: signal => this.remote.watch(sessionId, signal),
            ended: accepted => accepted
                ? new RemoteStreamCarrierError(`${name} ended before release`)
                : new Error(`${name} ended before its first frame`),
        });
        const dispose = () => stream.dispose();
        entry.dispose = dispose;
        void (async () => {
            try {
                for await (const item of stream) {
                    entry.latest = item.value;
                    this.received(sessionId, item.value);
                    for (const listener of [...entry.listeners])
                        this.notify(listener, item.value);
                    item.accept();
                }
            }
            catch (error) {
                this.failed(error);
            }
            finally {
                if (entry.dispose === dispose) {
                    entry.dispose = undefined;
                    this.track(dispose());
                }
            }
        })();
    }
    notify(listener, terminals) {
        try {
            listener(terminals);
        }
        catch (error) {
            this.failed(error);
        }
    }
    stop(entry) {
        if (entry.stopped)
            return;
        entry.stopped = true;
        const dispose = entry.dispose;
        entry.dispose = undefined;
        if (dispose !== undefined)
            this.track(dispose());
    }
    track(disposal) {
        const stopping = disposal.finally(() => { this.stopping.delete(stopping); });
        this.stopping.add(stopping);
    }
}
