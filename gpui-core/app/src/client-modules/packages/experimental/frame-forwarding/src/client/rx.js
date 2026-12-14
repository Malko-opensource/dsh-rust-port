import { assertNever } from "../../../../util/values/src/index.js";
import { validateView, validateWindow } from "./content.js";
import { mountElement } from "./element-mount.js";
import { FrameDiscardedError, FrameFailureError } from "./errors.js";
function sameWindow(left, right) {
    return left !== undefined && left.x === right.x && left.y === right.y && left.width === right.width && left.height === right.height;
}
function errorOf(error) {
    return error instanceof Error ? error : new Error(String(error));
}
export class FrameRx {
    rx;
    bridge;
    detach;
    failure;
    channel;
    readyWaiters = new Set();
    closing;
    viewportVersion = 0;
    viewportState;
    viewportReady = Promise.resolve();
    contentView;
    contentWindow;
    contentWindows = [];
    contentRequest;
    submittedGeneration;
    mountStop;
    mounted;
    stream;
    streamPending;
    streamDrain;
    eventListeners = new Set();
    eventTasks = [];
    deliveringEvents = false;
    eventsEnded = false;
    end = Promise.withResolvers();
    closed = this.end.promise;
    constructor(rx, bridge) {
        this.rx = rx;
        this.bridge = bridge;
        this.detach = bridge.attach(rx, {
            onFrame: (lease) => { this.arrive(lease); },
            onEvent: (event) => { this.channelEvent(event); },
        });
    }
    get connectionId() {
        return this.channel?.state === 'connected' ? this.channel.connectionId : undefined;
    }
    setViewport(viewport) {
        this.assertOpen();
        if (this.mountStop !== undefined)
            throw new Error('Native viewport is managed by mount.');
        return this.updateViewport(viewport).then(() => { });
    }
    get submittedWindow() { return this.mounted?.submittedWindow; }
    get viewport() { return this.viewportState; }
    setVisible(visible) {
        if (this.mounted === undefined)
            throw new Error('Frame visibility requires mount.');
        this.mounted.setVisible(visible);
    }
    setContentView(view) {
        if (this.mounted === undefined)
            throw new Error('Frame content requires mount.');
        if (view !== undefined)
            validateView(view);
        this.contentView = view === undefined ? undefined : { ...view };
        this.mounted.dirty();
    }
    setContentWindow(window) {
        if (this.mounted === undefined)
            throw new Error('Frame content requires mount.');
        validateWindow(window);
        if (sameWindow(this.contentWindow, window) && this.contentRequest !== undefined)
            return this.contentRequest;
        const desired = this.contentWindow = { ...window };
        const request = this.mounted.requestViewport();
        if (this.contentWindow === desired)
            this.contentRequest = request;
        return request;
    }
    contentSnapshot() {
        return this.contentView === undefined || this.contentWindows.length === 0 ? undefined
            : { view: this.contentView, windows: this.contentWindows };
    }
    mountViewport(value, completion) {
        this.contentRequest = completion;
        return this.automaticViewport(value, (viewport) => {
            if (this.contentWindow !== undefined) {
                const current = this.contentWindows.at(-1);
                const previous = sameWindow(current, this.contentWindow) ? this.contentWindows.at(-2) : current;
                this.contentWindows = [...previous === undefined ? [] : [previous], { ...this.contentWindow, generation: viewport.version }];
            }
            this.mounted?.pushContent();
        });
    }
    automaticViewport(value, beforeSend) {
        return this.updateViewport({ ...value, version: this.viewportVersion + 1 }, beforeSend ?? (() => { }));
    }
    acceptsGeneration(generation) {
        const content = this.contentSnapshot();
        if (content === undefined)
            return generation === this.viewportVersion;
        return (this.submittedGeneration === undefined || generation >= this.submittedGeneration)
            && content.windows.some(window => window.generation === generation);
    }
    updateViewport(initial, automatic) {
        if (initial.version <= this.viewportVersion)
            throw new Error('Native viewport version must increase.');
        const publish = (viewport) => {
            this.viewportVersion = viewport.version;
            this.viewportState = viewport;
            automatic?.(viewport);
            this.discardPending(true);
            this.deliverEvent({ kind: 'viewport', viewport }, false, false);
        };
        const sent = this.viewportReady.then(async () => {
            this.assertOpen();
            let viewport = initial;
            let result = await this.bridge.setViewport(this.rx, viewport);
            if (!result.applied && result.reason === 'stale-viewport' && automatic !== undefined && this.viewportState === initial) {
                this.assertOpen();
                viewport = { ...initial, version: result.currentVersion + 1 };
                publish(viewport);
                result = await this.bridge.setViewport(this.rx, viewport);
            }
            if (!result.applied && result.reason === 'stale-viewport')
                throw new Error(`Native viewport version must increase past ${result.currentVersion}.`);
            return viewport;
        });
        this.viewportReady = sent.then(() => { }, () => { });
        publish(initial);
        return sent;
    }
    ready(signal) {
        this.assertOpen();
        const current = this.readyConnection();
        if (current !== undefined)
            return Promise.resolve(current);
        if (signal?.aborted === true)
            return Promise.reject(new FrameDiscardedError('cancelled'));
        return new Promise((resolve, reject) => {
            const abort = () => {
                this.readyWaiters.delete(waiter);
                reject(new FrameDiscardedError('cancelled'));
            };
            const waiter = {
                resolve: (connectionId) => { signal?.removeEventListener('abort', abort); resolve(connectionId); },
                reject: (error) => { signal?.removeEventListener('abort', abort); reject(error); },
            };
            this.readyWaiters.add(waiter);
            signal?.addEventListener('abort', abort, { once: true });
        });
    }
    consume(present, failure) {
        this.assertOpen();
        if (this.stream !== undefined) {
            throw new Error('Native channel already has a frame consumer.');
        }
        return this.startStream(present, failure);
    }
    startStream(present, failure) {
        const stream = { present, failure };
        this.stream = stream;
        return () => {
            if (this.stream !== stream)
                return;
            this.stream = undefined;
            this.streamPending?.release();
            this.streamPending = undefined;
        };
    }
    mount(element, failure, options) {
        this.assertOpen();
        if (this.stream !== undefined) {
            throw new Error('Native channel already has a frame consumer.');
        }
        let display;
        const stopStream = this.startStream(frame => display?.present(frame), (error) => { stop(error); });
        const stop = (error) => {
            if (this.mountStop !== stop)
                return false;
            this.mountStop = undefined;
            this.mounted = undefined;
            this.contentView = undefined;
            this.contentWindow = undefined;
            this.contentWindows = [];
            this.contentRequest = undefined;
            stopStream();
            try {
                display?.dispose(error);
            }
            catch (cleanupError) {
                console.error('Frame mount cleanup failed', cleanupError);
            }
            if (error !== undefined) {
                try {
                    failure(error);
                }
                catch (listenerError) {
                    console.error('Native frame failure listener failed', listenerError);
                }
            }
            return true;
        };
        this.mountStop = stop;
        try {
            display = mountElement(element, {
                content: () => this.contentSnapshot(),
                viewport: (viewport, completion) => this.mountViewport(viewport, completion),
                report: (event) => { this.channelEvent(event); },
                failure: (error) => { stop(error); },
            }, options?.visible ?? true);
            this.mounted = display;
        }
        catch (error) {
            stop();
            throw error;
        }
        return () => {
            const viewport = this.viewportState;
            if (!stop())
                return;
            if (viewport?.visible && !this.eventsEnded && this.viewportState === viewport) {
                void this.automaticViewport({ ...viewport, visible: false }).catch((error) => {
                    if (!(error instanceof FrameDiscardedError && error.reason === 'closed')) {
                        console.error('Frame unmount viewport failed', error);
                    }
                });
            }
        };
    }
    onEvent(listener) {
        if (this.eventsEnded)
            return () => { };
        const subscription = (event) => { listener(event); };
        this.eventListeners.add(subscription);
        this.queueEvents(() => {
            const snapshot = [
                ...this.channel === undefined ? [] : [{ kind: 'state', channel: this.channel }],
                ...this.viewportState === undefined ? [] : [{ kind: 'viewport', viewport: this.viewportState }],
                { kind: 'content', submittedGeneration: this.submittedGeneration },
            ];
            for (const event of snapshot) {
                if (this.eventsEnded)
                    break;
                this.notifyEvent(subscription, event);
            }
        });
        return () => { this.eventListeners.delete(subscription); };
    }
    close() {
        if (this.closing === undefined) {
            const completion = Promise.withResolvers();
            this.closing = completion.promise;
            void this.closeChannel().then(() => { completion.resolve(undefined); }, completion.reject);
        }
        return this.closing;
    }
    async closeChannel() {
        const notify = !this.eventsEnded;
        this.eventsEnded = true;
        this.detach();
        this.mountStop?.(new FrameDiscardedError('closed'));
        this.stream = undefined;
        this.discardPending();
        this.rejectReady(new FrameDiscardedError('closed'));
        this.end.resolve('closed');
        if (notify) {
            const channel = { state: 'closed', cause: 'closed', reason: 'Native channel closed.' };
            this.channel = channel;
            this.deliverEvent({ kind: 'state', channel }, false, true);
        }
        await this.streamDrain;
    }
    async drainStream() {
        if (this.streamDrain !== undefined)
            return;
        const completion = Promise.withResolvers();
        this.streamDrain = completion.promise;
        try {
            while (this.stream !== undefined && this.streamPending !== undefined) {
                const stream = this.stream;
                const lease = this.streamPending;
                this.streamPending = undefined;
                if (!this.acceptsGeneration(lease.metadata.generation)) {
                    lease.release();
                    continue;
                }
                try {
                    try {
                        await stream.present({ image: lease.frame, metadata: lease.metadata });
                    }
                    finally {
                        lease.release();
                    }
                }
                catch (error) {
                    this.reportStreamFailure(errorOf(error), stream);
                }
            }
        }
        finally {
            this.streamDrain = undefined;
            completion.resolve();
        }
    }
    reportStreamFailure(error, stream = this.stream) {
        try {
            stream?.failure(error);
        }
        catch (listenerError) {
            console.error('Native frame failure listener failed', listenerError);
        }
    }
    assertOpen() {
        if (this.closing !== undefined)
            throw new FrameDiscardedError('closed');
        if (this.failure !== undefined)
            throw this.failure;
    }
    readyConnection() {
        const channel = this.channel;
        if (channel?.state !== 'connected')
            return undefined;
        return this.viewportVersion === 0 || channel.viewportVersion === this.viewportVersion ? channel.connectionId : undefined;
    }
    queueEvents(task) {
        this.eventTasks.push(task);
        if (this.deliveringEvents)
            return;
        this.deliveringEvents = true;
        try {
            for (let next = this.eventTasks.shift(); next !== undefined; next = this.eventTasks.shift())
                next();
        }
        finally {
            this.deliveringEvents = false;
        }
    }
    notifyEvent(listener, event) {
        if (!this.eventListeners.has(listener))
            return;
        try {
            listener(event);
        }
        catch (error) {
            console.error('Native channel event listener failed', error);
        }
    }
    deliverEvent(event, apply, terminal) {
        const listeners = [...this.eventListeners];
        this.queueEvents(() => {
            if (event.kind === 'content' && event.submittedGeneration === undefined && this.submittedGeneration === undefined)
                return;
            if (apply)
                this.applyEvent(event);
            for (const listener of listeners)
                this.notifyEvent(listener, event);
            if (terminal)
                this.eventListeners.clear();
        });
    }
    channelEvent(event) {
        if (this.eventsEnded)
            return;
        const terminal = event.kind === 'failure' || event.kind === 'state' && event.channel.state === 'closed';
        if (terminal)
            this.eventsEnded = true;
        this.deliverEvent(event, true, terminal);
    }
    applyEvent(event) {
        switch (event.kind) {
            case 'state':
                this.applyState(event.channel);
                return;
            case 'error': {
                if (event.connectionId !== this.connectionId)
                    return;
                if (this.mountStop === undefined)
                    this.reportStreamFailure(new FrameFailureError(event.source, event.error));
                return;
            }
            case 'failure':
                this.terminate(new Error(event.error), 'failed');
                return;
            case 'viewport':
                this.viewportState = event.viewport;
                return;
            case 'content':
                this.submittedGeneration = event.submittedGeneration;
                return;
            default: return assertNever(event);
        }
    }
    applyState(state) {
        if (this.closing !== undefined || this.failure !== undefined)
            return;
        this.channel = state;
        if (state.state === 'closed') {
            const { cause } = state;
            this.terminate(cause === 'failed' ? new Error(state.reason) : new FrameDiscardedError(cause), cause);
            return;
        }
        const ready = this.readyConnection();
        if (ready === undefined)
            return;
        const waiters = [...this.readyWaiters];
        this.readyWaiters.clear();
        for (const waiter of waiters)
            waiter.resolve(ready);
    }
    terminate(error, cause) {
        this.end.resolve(cause);
        this.failure = error;
        this.discardPending();
        this.rejectReady(error);
        this.reportStreamFailure(error);
    }
    rejectReady(error) {
        const waiters = [...this.readyWaiters];
        this.readyWaiters.clear();
        for (const waiter of waiters)
            waiter.reject(error);
    }
    arrive(lease) {
        const metadata = lease.metadata;
        if (this.closing !== undefined || this.failure !== undefined || metadata.rx !== this.rx
            || metadata.connectionId !== this.connectionId || !this.acceptsGeneration(metadata.generation)) {
            lease.release();
            return;
        }
        if (this.stream !== undefined) {
            this.streamPending?.release();
            this.streamPending = lease;
            void this.drainStream();
        }
        else
            lease.release();
    }
    discardPending(preserveContent = false) {
        const pending = this.streamPending;
        if (pending === undefined)
            return;
        if (preserveContent && this.contentSnapshot() !== undefined && this.acceptsGeneration(pending.metadata.generation))
            return;
        pending.release();
        this.streamPending = undefined;
    }
}
