export async function browserWorkspace(source, sessionId, signal) {
    signal.throwIfAborted();
    if (source.getSnapshot().phase !== 'ready') {
        await new Promise((resolve, reject) => {
            const abort = () => {
                stop();
                const reason = signal.reason;
                reject(reason);
            };
            const stop = source.subscribe(() => {
                if (source.getSnapshot().phase !== 'ready')
                    return;
                stop();
                signal.removeEventListener('abort', abort);
                resolve();
            });
            signal.addEventListener('abort', abort, { once: true });
        });
    }
    signal.throwIfAborted();
    const workspace = source.getSnapshot().items.find(item => item.sessionIds.some(id => id === sessionId));
    return workspace === undefined ? `session:${sessionId}` : `cwd:${workspace.path}`;
}
