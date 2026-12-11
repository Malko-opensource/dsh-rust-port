export function createCatalogSource(deps) {
    let snapshot = { records: [], status: 'loading', deleting: [], settled: false, readRequest: 0, readSettled: 0 };
    const listeners = new Set();
    let disposers = [];
    let epoch = 0;
    let lifecycle = 0;
    const publish = (next) => {
        snapshot = next;
        for (const listener of listeners)
            listener();
    };
    const read = async (request, current) => {
        let result;
        try {
            result = await deps.list();
        }
        catch (_error) {
            if (current === epoch)
                publish({ ...snapshot, status: 'error' });
            return;
        }
        if (current !== epoch)
            return;
        publish(result.ok
            ? { ...snapshot, records: result.value, status: 'ready', settled: true, readSettled: request }
            : { ...snapshot, status: 'error' });
    };
    let batching = false;
    let inFlight;
    let inFlightRequest = 0;
    const refresh = (supersede = false, since = 0) => {
        const request = snapshot.readRequest + 1;
        publish({ ...snapshot, status: 'loading', readRequest: request });
        if (!supersede && batching && inFlight !== undefined && inFlightRequest > since)
            return inFlight;
        if (!batching) {
            batching = true;
            void Promise.resolve().then(() => { batching = false; });
        }
        const current = ++epoch;
        const pending = read(request, current);
        inFlightRequest = request;
        inFlight = pending;
        void pending.finally(() => { if (inFlight === pending)
            inFlight = undefined; });
        return pending;
    };
    const invalidate = () => { void refresh(true); };
    const remove = async (id) => {
        if (snapshot.deleting.includes(id))
            return 'pending';
        const started = lifecycle;
        publish({ ...snapshot, deleting: [...snapshot.deleting, id] });
        let result;
        try {
            result = await deps.remove(id);
        }
        catch (_error) {
            if (started === lifecycle) {
                publish({ ...snapshot, deleting: snapshot.deleting.filter(value => value !== id) });
            }
            return 'failed';
        }
        if (started !== lifecycle)
            return result.ok ? 'deleted' : 'failed';
        publish({ ...snapshot, deleting: snapshot.deleting.filter(value => value !== id) });
        if (result.ok)
            await refresh(true);
        return result.ok ? 'deleted' : 'failed';
    };
    return {
        hooks: {
            catalog: {
                getSnapshot: () => snapshot,
                subscribe(listener) {
                    listeners.add(listener);
                    if (listeners.size === 1) {
                        lifecycle++;
                        disposers = [deps.subscribeChanged(invalidate), deps.subscribeReset(invalidate)];
                        invalidate();
                    }
                    return () => {
                        listeners.delete(listener);
                        if (listeners.size !== 0)
                            return;
                        for (const dispose of disposers)
                            dispose();
                        disposers = [];
                        epoch++;
                        lifecycle++;
                        snapshot = { ...snapshot, deleting: [] };
                    };
                },
            },
        },
        onDelete: remove,
        onRetry: (since = 0) => refresh(false, since),
        retainCreated: (record) => {
            epoch++;
            if (!snapshot.records.some(item => item.id === record.id))
                publish({ ...snapshot, records: [...snapshot.records, record] });
        },
    };
}
