export function retainDocumentTabs(ctx) {
    const retained = new Map();
    ctx.effect(() => () => { for (const forget of retained.values())
        forget(); });
    return (tabId, signal, forgetTab) => {
        if (signal.aborted) {
            forgetTab(tabId);
            return;
        }
        if (retained.has(signal))
            return;
        const forget = () => {
            signal.removeEventListener('abort', forget);
            retained.delete(signal);
            forgetTab(tabId);
        };
        retained.set(signal, forget);
        signal.addEventListener('abort', forget, { once: true });
    };
}
