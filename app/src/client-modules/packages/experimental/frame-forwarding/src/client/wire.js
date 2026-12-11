import { assertNever } from "../../../../util/values/src/index.js";
function natural(value) {
    return typeof value === 'number' && Number.isSafeInteger(value) && value >= 0;
}
function frameMetadata(value) {
    if (typeof value !== 'object' || value === null)
        return undefined;
    const { rx, connectionId, requestId, frameId, generation, revision, width, height } = value;
    if (typeof rx !== 'string' || rx === '' || !natural(connectionId) || connectionId === 0 || typeof requestId !== 'string'
        || !natural(frameId) || !natural(generation) || !natural(revision) || !natural(width) || !natural(height)) {
        return undefined;
    }
    return { rx: rx, connectionId: connectionId, requestId, frameId, generation, revision, width, height };
}
const vanishedChannel = {
    kind: 'state', channel: { state: 'closed', cause: 'lost', reason: 'Native channel closed while the renderer was not subscribed' },
};
const maxUnattachedClosures = 64;
export function adaptFrameForwardingBridge(textures, remote) {
    const routes = new Map();
    let states = new Map();
    const boundClosures = () => {
        const unattached = [...states.values()].filter(({ rx, channel }) => channel.state === 'closed' && !routes.has(rx));
        for (const { rx } of unattached.slice(0, Math.max(0, unattached.length - maxUnattachedClosures)))
            states.delete(rx);
    };
    let failure;
    let disposed = false;
    const deliver = (lease) => {
        const metadata = frameMetadata(lease.metadata);
        const route = metadata === undefined ? undefined : routes.get(metadata.rx);
        if (metadata === undefined || route === undefined) {
            lease.release();
            return;
        }
        route.onFrame({ frame: lease.frame, metadata, release: () => { lease.release(); } });
    };
    const endRoutes = (event) => {
        const active = [...routes.values()];
        routes.clear();
        for (const route of active)
            route.onEvent(event);
    };
    const unsubscribe = textures.onFrame(deliver);
    const bridge = {
        async setViewport(rx, viewport) {
            if (failure !== undefined)
                throw new Error(failure.error);
            const result = await remote.viewport(rx, viewport);
            if (!result.ok)
                throw new Error(result.error.message);
            return result.value;
        },
        attach(rx, receiver) {
            const onEvent = (event) => {
                try {
                    receiver.onEvent(event);
                }
                catch (error) {
                    console.error('Native channel listener failed', error);
                }
            };
            if (failure !== undefined) {
                onEvent(failure);
                return () => { };
            }
            if (routes.has(rx))
                throw new Error('Native channel already has a frame consumer');
            const detach = () => {
                if (routes.get(rx) !== route)
                    return;
                routes.delete(rx);
                if (states.get(rx)?.channel.state === 'closed')
                    states.delete(rx);
            };
            const route = {
                onEvent,
                onFrame(lease) {
                    try {
                        receiver.onFrame(lease);
                    }
                    catch (error) {
                        lease.release();
                        if (routes.get(rx) !== route)
                            return;
                        detach();
                        onEvent({ kind: 'failure', error: error instanceof Error ? error.message : String(error) });
                    }
                },
            };
            routes.set(rx, route);
            const known = states.get(rx);
            if (known !== undefined)
                onEvent({ kind: 'state', channel: known.channel });
            return detach;
        },
        apply(event) {
            if (failure !== undefined)
                return;
            switch (event.kind) {
                case 'snapshot': {
                    const previous = states;
                    states = new Map(event.channels.map(channel => [channel.rx, channel]));
                    for (const rx of previous.keys())
                        if (!states.has(rx))
                            routes.get(rx)?.onEvent(vanishedChannel);
                    for (const { rx, channel } of event.channels)
                        routes.get(rx)?.onEvent({ kind: 'state', channel });
                    boundClosures();
                    return;
                }
                case 'state': {
                    const known = states.get(event.rx);
                    if (known !== undefined && known.sequence >= event.sequence)
                        return;
                    const { rx, sequence, channel } = event;
                    states.delete(rx);
                    states.set(rx, { rx, sequence, channel });
                    routes.get(rx)?.onEvent({ kind: 'state', channel });
                    if (channel.state === 'closed')
                        boundClosures();
                    return;
                }
                case 'error': {
                    const { rx, connectionId, source, requestId, error } = event;
                    routes.get(rx)?.onEvent({ kind: 'error', connectionId, source, ...requestId === undefined ? {} : { requestId }, error });
                    return;
                }
                default: return assertNever(event);
            }
        },
        fail(message) {
            if (disposed || failure !== undefined)
                return;
            const event = { kind: 'failure', error: message };
            failure = event;
            states = new Map();
            endRoutes(event);
        },
        dispose() {
            disposed = true;
            endRoutes({ kind: 'failure', error: 'Frame-forwarding Client disposed.' });
            unsubscribe();
        },
    };
    return bridge;
}
