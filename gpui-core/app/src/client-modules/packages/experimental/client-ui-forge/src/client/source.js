export const HIDDEN_GRACE_MS = 30_000;
export const pageVisibility = {
    hidden: () => document.visibilityState === 'hidden',
    subscribe: (listener) => {
        document.addEventListener('visibilitychange', listener);
        return () => { document.removeEventListener('visibilitychange', listener); };
    },
};
export function createStreamSource(deps, initial, fold) {
    let snapshot = { state: initial, disconnected: false };
    const listeners = new Set();
    let running;
    let stopReset;
    let stopVisibility;
    let hiding;
    let paused = false;
    const publish = (next) => {
        snapshot = next;
        for (const listener of [...listeners])
            listener();
    };
    const stop = () => {
        const stopped = running;
        running = undefined;
        stopped?.controller.abort();
        stopped?.stream.dispose();
    };
    const start = () => {
        const controller = new AbortController();
        const opened = { controller, stream: deps.open(controller.signal) };
        running = opened;
        if (snapshot.disconnected)
            publish({ ...snapshot, disconnected: false });
        void (async () => {
            try {
                for await (const frame of opened.stream) {
                    if (running !== opened)
                        return;
                    publish({ state: fold(snapshot.state, frame), disconnected: false });
                }
            }
            catch (error) {
                void error;
            }
            if (running !== opened)
                return;
            running = undefined;
            publish({ ...snapshot, disconnected: true });
        })();
    };
    const reconnect = () => {
        if (listeners.size === 0 || running !== undefined)
            return;
        start();
    };
    const visibilityChanged = () => {
        if (deps.visibility?.hidden() === true) {
            hiding ??= setTimeout(() => {
                hiding = undefined;
                paused = true;
                stop();
            }, HIDDEN_GRACE_MS);
            return;
        }
        clearTimeout(hiding);
        hiding = undefined;
        if (!paused)
            return;
        paused = false;
        reconnect();
    };
    const close = () => {
        listeners.clear();
        stopReset?.();
        stopReset = undefined;
        stopVisibility?.();
        stopVisibility = undefined;
        clearTimeout(hiding);
        hiding = undefined;
        paused = false;
        stop();
    };
    return {
        observable: {
            getSnapshot: () => snapshot,
            subscribe(listener) {
                listeners.add(listener);
                if (listeners.size === 1) {
                    stopReset = deps.subscribeReset(() => {
                        stop();
                        if (!paused)
                            reconnect();
                    });
                    stopVisibility = deps.visibility?.subscribe(visibilityChanged);
                    start();
                    visibilityChanged();
                }
                return () => {
                    listeners.delete(listener);
                    if (listeners.size === 0)
                        close();
                };
            },
        },
        reconnect,
        close,
    };
}
export function createPanelSource(deps) {
    const source = createStreamSource(deps, null, (_previous, state) => state);
    return { hooks: { panel: source.observable }, reconnect: source.reconnect, close: source.close };
}
export function foldStates(states, frame) {
    const next = frame.type === 'baseline' ? new Map() : new Map(states);
    for (const state of frame.states)
        next.set(state.url, state);
    return next;
}
export function createNoticeSource() {
    let notice = null;
    let seq = 0;
    const listeners = new Set();
    const publish = (next) => {
        notice = next;
        for (const listener of [...listeners])
            listener();
    };
    return {
        hooks: {
            notice: {
                getSnapshot: () => notice,
                subscribe(listener) {
                    listeners.add(listener);
                    return () => { listeners.delete(listener); };
                },
            },
        },
        report: (key, options = {}) => {
            publish({ key, params: options.params ?? {}, tone: options.tone ?? 'failure', undo: options.undo, seq: ++seq });
        },
        dismiss: () => { publish(null); },
    };
}
