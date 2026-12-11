import { randomUUID } from "../../../../../../ported/packages/util/crypto/src/browser-base64.js";
export class OfficeFrameTimeoutError extends Error {
    constructor(message) { super(message); this.name = 'OfficeFrameTimeoutError'; }
}
export class FrameForwardingOfficeSession {
    rx;
    frameTimeoutMs;
    unmount;
    mountFailure;
    closing;
    mountVersion = 0;
    surfaceVisible = true;
    trimming = false;
    detachPlayback;
    constructor(rx, frameTimeoutMs) {
        this.rx = rx;
        this.frameTimeoutMs = frameTimeoutMs;
    }
    syncVisible() {
        if (this.unmount !== undefined)
            this.rx.setVisible(this.surfaceVisible && !this.trimming);
    }
    mount(element, failure, visible = true) {
        if (this.unmount !== undefined)
            throw new Error('Office document already has a mount.');
        this.mountFailure = undefined;
        this.surfaceVisible = visible;
        this.mountVersion = this.rx.viewport?.version ?? 0;
        let detach = () => { };
        const stop = () => {
            if (this.unmount !== stop)
                return;
            this.unmount = undefined;
            detach();
        };
        this.unmount = stop;
        try {
            detach = this.rx.mount(element, (error) => {
                this.mountFailure = error;
                stop();
                failure(error);
            }, { visible: this.surfaceVisible && !this.trimming });
        }
        catch (error) {
            stop();
            throw error;
        }
        return stop;
    }
    setVisible(visible) {
        this.surfaceVisible = visible;
        this.syncVisible();
    }
    setContentView(view) { if (this.unmount !== undefined)
        this.rx.setContentView(view); }
    async ready(signal) {
        const viewport = await this.waitViewport(viewport => viewport.version > this.mountVersion, signal);
        if (viewport === undefined)
            return;
        const deadline = AbortSignal.timeout(this.frameTimeoutMs);
        await this.rx.ready(signal === undefined ? deadline : AbortSignal.any([deadline, signal]));
    }
    async trim(signal) {
        if (this.unmount === undefined)
            return;
        const acknowledged = this.waitViewport(viewport => !viewport.visible, signal);
        this.trimming = true;
        this.syncVisible();
        try {
            if (await acknowledged !== undefined)
                await this.ready(signal);
        }
        finally {
            this.trimming = false;
            this.syncVisible();
        }
    }
    waitViewport(accept, signal) {
        if (this.mountFailure !== undefined)
            return Promise.reject(this.mountFailure);
        if (signal?.aborted)
            return Promise.resolve(undefined);
        const current = this.rx.viewport;
        if (current !== undefined && accept(current))
            return Promise.resolve(current);
        const wait = Promise.withResolvers();
        const onAbort = () => {
            if (this.mountFailure !== undefined)
                wait.reject(this.mountFailure);
            else
                wait.resolve(undefined);
        };
        signal?.addEventListener('abort', onAbort, { once: true });
        const remove = this.rx.onEvent((event) => {
            if (event.kind === 'viewport' && accept(event.viewport))
                wait.resolve(event.viewport);
            else if (event.kind === 'failure' || (event.kind === 'state' && event.channel.state === 'closed'))
                wait.reject(this.mountFailure ?? new Error('Office mount closed.'));
        });
        const timer = setTimeout(() => { wait.reject(new OfficeFrameTimeoutError('Office viewport timed out.')); }, this.frameTimeoutMs);
        return wait.promise.finally(() => {
            clearTimeout(timer);
            remove();
            signal?.removeEventListener('abort', onAbort);
        });
    }
    startPlayback(element, send, failure, waiting, visible = true) {
        const detach = this.mount(element, failure, visible), streamId = randomUUID();
        const lifetime = new AbortController();
        let needsDisable = false, received = false, stopping, generation = 0;
        let timer;
        const loaded = () => { received = true; clearTimeout(timer); waiting(false); };
        element.addEventListener('loadeddata', loaded, true);
        const ready = (async () => {
            try {
                await this.ready(lifetime.signal);
            }
            catch (error) {
                if (lifetime.signal.aborted && this.mountFailure === undefined)
                    return;
                throw error;
            }
            if (lifetime.signal.aborted)
                return;
            const viewport = this.rx.viewport;
            generation = viewport.version;
            needsDisable = true;
            needsDisable = await send({ action: 'stream', enabled: true, streamId, generation }, lifetime.signal) !== undefined;
            if (!lifetime.signal.aborted && !received)
                timer = setTimeout(() => { waiting(true); }, this.frameTimeoutMs);
        })();
        const retire = () => {
            if (this.detachPlayback === retire)
                this.detachPlayback = undefined;
            lifetime.abort();
            clearTimeout(timer);
            element.removeEventListener('loadeddata', loaded, true);
            detach();
        };
        this.detachPlayback = retire;
        return {
            ready,
            resize: async (pixelWidth, pixelHeight) => {
                await ready;
                if (!lifetime.signal.aborted)
                    await send({ action: 'resize', pixelWidth, pixelHeight }, lifetime.signal);
            },
            stop: () => {
                retire();
                return stopping ??= ready.catch((_error) => { }).then(async () => {
                    if (needsDisable && this.closing === undefined)
                        await send({ action: 'stream', enabled: false, streamId, generation });
                });
            },
        };
    }
    close() {
        if (this.closing !== undefined)
            return this.closing;
        const completion = Promise.withResolvers();
        this.closing = completion.promise;
        this.detachPlayback?.();
        this.unmount?.();
        void this.rx.close().then(completion.resolve, completion.reject);
        return this.closing;
    }
}
