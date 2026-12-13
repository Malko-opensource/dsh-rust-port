import { Service } from "../../../../../../ported/vendor/cordis/src/index.js";
import { RemoteStreamCarrierError } from "../../../../../../gateway/client/index.js";
export class ClientJobs extends Service {
    remote;
    model;
    state;
    rowsEntries = new Map();
    observations = new Map();
    constructor(ctx, remote, model) {
        super(ctx, 'jobs');
        this.remote = remote;
        this.model = model;
        this.state = model;
        ctx.effect(() => async () => {
            const open = [...this.rowsEntries.values(), ...this.observations.values()];
            this.rowsEntries.clear();
            this.observations.clear();
            for (const entry of open)
                entry.stopped = true;
            await Promise.allSettled(open.map(entry => entry.dispose()));
        }, 'job-controller.client.streams');
    }
    kill(sessionId, id) {
        return this.remote.job.kill({ sessionId, jobId: id });
    }
    watchRows(sessionId) {
        return this.acquire(this.rowsEntries, String(sessionId), () => this.startRows(sessionId), () => { this.model.rowsDropped(sessionId); });
    }
    observe(sessionId, id) {
        return this.acquire(this.observations, String(id), () => this.startObservation(sessionId, id), () => { this.model.observeStopped(id); });
    }
    acquire(entries, key, start, cleared) {
        const existing = entries.get(key);
        if (existing !== undefined && !existing.stopped) {
            existing.refs += 1;
            return this.releaser(entries, key, existing, cleared);
        }
        const entry = start();
        entries.set(key, entry);
        return this.releaser(entries, key, entry, cleared);
    }
    releaser(entries, key, entry, cleared) {
        let released = false;
        return () => {
            if (released)
                return;
            released = true;
            entry.refs -= 1;
            if (entry.refs > 0)
                return;
            if (entries.get(key) === entry)
                entries.delete(key);
            entry.stopped = true;
            void entry.dispose().then(() => {
                if (entries.has(key))
                    return;
                cleared();
            });
        };
    }
    startRows(sessionId) {
        const name = `job rows ${String(sessionId)}`;
        const stream = this.remote.$stream({
            name,
            open: signal => this.remote.job.list({ sessionId }, signal),
            ended: accepted => accepted
                ? new RemoteStreamCarrierError(`${name} ended before release`)
                : new Error(`${name} ended before its first frame`),
        });
        const entry = {
            refs: 1,
            stopped: false,
            dispose: () => stream.dispose(),
        };
        void (async () => {
            try {
                for await (const item of stream) {
                    this.model.rowsReplaced(sessionId, item.value.jobs);
                    item.accept();
                }
            }
            catch {
                if (!entry.stopped)
                    this.model.rowsDropped(sessionId);
            }
            finally {
                entry.stopped = true;
                void entry.dispose();
            }
        })();
        return entry;
    }
    startObservation(sessionId, id) {
        const name = `job observation ${String(id)}`;
        const stream = this.remote.$stream({
            name,
            open: (signal) => {
                const from = this.model.cursorOf(id);
                return this.remote.job.follow({
                    jobId: id,
                    ...sessionId !== undefined ? { sessionId } : {},
                    ...from !== undefined ? { from } : {},
                }, signal);
            },
            ended: accepted => accepted
                ? new RemoteStreamCarrierError(`${name} ended before settlement`)
                : new Error(`${name} ended before its anchor`),
        });
        const entry = {
            refs: 1,
            stopped: false,
            dispose: () => stream.dispose(),
        };
        void (async () => {
            try {
                for await (const item of stream) {
                    const frame = item.value;
                    if (frame.type === 'opened') {
                        this.model.observeOpened(id, frame);
                        item.accept();
                        continue;
                    }
                    if (frame.type === 'output') {
                        this.model.observeOutput(id, frame);
                        continue;
                    }
                    this.model.observeSettled(id);
                    break;
                }
            }
            catch (error) {
                if (!entry.stopped)
                    this.model.observeFailed(id, error);
            }
            finally {
                entry.stopped = true;
                void entry.dispose();
            }
        })();
        return entry;
    }
}
