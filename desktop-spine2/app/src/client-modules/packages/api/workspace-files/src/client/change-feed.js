function keyOf(path) {
    return path.replace(/\\/g, '/');
}
class Follower {
    leave;
    pending = [];
    started = Promise.withResolvers();
    wake;
    ended = false;
    hostKey;
    ready = this.started.promise;
    constructor(leave) {
        this.leave = leave;
    }
    bind(absolutePath) {
        this.hostKey = keyOf(absolutePath);
    }
    start() {
        this.started.resolve(true);
    }
    push(notice, key) {
        this.pending.push({ key, notice });
        this.wake?.();
    }
    end() {
        this.ended = true;
        this.started.resolve(false);
        this.wake?.();
    }
    dispose() {
        this.leave();
    }
    async *[Symbol.asyncIterator]() {
        try {
            while (true) {
                const next = this.pending.shift();
                if (next !== undefined) {
                    if (next.notice.kind === 'refresh' || this.hostKey === undefined || next.key === this.hostKey)
                        yield next.notice;
                    continue;
                }
                if (this.ended)
                    return;
                await new Promise((resolve) => { this.wake = resolve; });
                this.wake = undefined;
            }
        }
        finally {
            this.dispose();
        }
    }
}
class SessionFeed {
    onClose;
    followers = new Set();
    stream;
    closed = false;
    started = false;
    acknowledged = false;
    constructor(remote, sessionId, path, after, onClose) {
        this.onClose = onClose;
        this.stream = remote.$stream({
            name: `workspace file changes of ${sessionId}`,
            open: (signal) => {
                this.started = false;
                return openAfter(after, () => remote.workspaceFiles.changes(sessionId, path, signal));
            },
            ended: () => new Error(`workspace file changes of ${sessionId} ended`),
        });
        void this.pump();
    }
    add(follower) {
        this.followers.add(follower);
        if (this.started)
            follower.start();
    }
    remove(follower) {
        this.followers.delete(follower);
        if (this.followers.size === 0)
            this.close();
    }
    async pump() {
        try {
            for await (const item of this.stream) {
                const frame = item.value;
                switch (frame.kind) {
                    case 'ready':
                        item.accept();
                        this.started = true;
                        for (const follower of this.followers) {
                            follower.start();
                            if (this.acknowledged)
                                follower.push({ kind: 'refresh' }, '');
                        }
                        this.acknowledged = true;
                        break;
                    case 'change': {
                        const key = keyOf(frame.change.absolutePath);
                        const notice = editOf(frame.change);
                        for (const follower of this.followers)
                            follower.push(notice, key);
                        break;
                    }
                    default:
                        assertNever(frame);
                }
            }
        }
        catch (_streamEnded) {
        }
        finally {
            this.close();
        }
    }
    close() {
        if (this.closed)
            return;
        this.closed = true;
        const closed = this.stream.dispose();
        for (const follower of this.followers)
            follower.end();
        this.followers.clear();
        this.onClose(closed);
    }
}
async function* openAfter(after, open) {
    await after;
    yield* open();
}
function editOf(frame) {
    return 'absent' in frame ? { kind: 'absent' } : { kind: 'changed', version: frame.version };
}
function assertNever(frame) {
    throw new Error(`Unexpected workspace file watch frame: ${JSON.stringify(frame)}`);
}
export class ChangeFeed {
    remote;
    sessions = new Map();
    closing = new Map();
    constructor(remote) {
        this.remote = remote;
    }
    follow(sessionId, path, signal) {
        const feed = signal.aborted ? undefined : this.feedOf(sessionId, path);
        const leave = () => {
            signal.removeEventListener('abort', leave);
            follower.end();
            feed?.remove(follower);
        };
        const follower = new Follower(leave);
        if (feed === undefined) {
            follower.end();
        }
        else {
            feed.add(follower);
            signal.addEventListener('abort', leave, { once: true });
        }
        return follower;
    }
    async settle() {
        await Promise.all(this.closing.values());
    }
    feedOf(sessionId, path) {
        const key = JSON.stringify([sessionId, path]);
        const existing = this.sessions.get(key);
        if (existing !== undefined)
            return existing;
        const feed = new SessionFeed(this.remote, sessionId, path, this.closing.get(key), (closed) => {
            this.sessions.delete(key);
            const tracked = closed.then(() => undefined, () => undefined).then(() => {
                if (this.closing.get(key) === tracked)
                    this.closing.delete(key);
            });
            this.closing.set(key, tracked);
        });
        this.sessions.set(key, feed);
        return feed;
    }
}
