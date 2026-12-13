function presenceOf(result) {
    if (result.ok)
        return 'present';
    switch (result.error.code) {
        case 'workspace-file/not-regular-file':
            return 'present';
        case 'workspace-file/not-found':
            return 'absent';
        default:
            return undefined;
    }
}
export function createPathPresence(stat) {
    const lifetime = new AbortController();
    const entries = new Map();
    const publish = (entry, presence) => {
        entry.presence = presence;
        for (const listener of [...entry.listeners])
            listener();
    };
    const probe = (entry, sessionId, path) => {
        if (entry.probing || entry.presence !== undefined || lifetime.signal.aborted)
            return;
        entry.probing = true;
        void stat(sessionId, path, lifetime.signal).then((result) => {
            const presence = presenceOf(result);
            if (presence === undefined || entry.presence !== undefined || lifetime.signal.aborted)
                return;
            publish(entry, presence);
        }).finally(() => { entry.probing = false; });
    };
    const entryFor = (sessionId, path) => {
        const key = JSON.stringify([sessionId, path]);
        const existing = entries.get(key);
        if (existing !== undefined)
            return existing;
        const entry = {
            presence: undefined,
            probing: false,
            listeners: new Set(),
            source: {
                getSnapshot: () => entry.presence,
                subscribe: (listener) => {
                    entry.listeners.add(listener);
                    probe(entry, sessionId, path);
                    return () => { entry.listeners.delete(listener); };
                },
            },
        };
        entries.set(key, entry);
        return entry;
    };
    return {
        source: (sessionId, path) => entryFor(sessionId, path).source,
        confirm(sessionId, path) {
            const entry = entryFor(sessionId, path);
            if (entry.presence !== 'present')
                publish(entry, 'present');
        },
        dispose() {
            lifetime.abort();
        },
    };
}
