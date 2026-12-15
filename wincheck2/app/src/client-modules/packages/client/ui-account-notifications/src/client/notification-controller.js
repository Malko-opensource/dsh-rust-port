function expired(displayUntil, at) {
    if (displayUntil === null)
        return false;
    const expires = Date.parse(displayUntil);
    return !Number.isNaN(expires) && expires <= at;
}
export function createNotificationController(options) {
    let scope;
    let locale = options.locale;
    let contentGeneration = 0;
    let current = [];
    let poll;
    const reported = new Set();
    const setCurrent = (notices) => {
        if (notices.length === current.length && notices.every((notice, index) => {
            return JSON.stringify(notice) === JSON.stringify(current[index]);
        }))
            return;
        const retained = new Set(notices.map(notice => notice.id));
        for (const id of reported)
            if (!retained.has(id))
                reported.delete(id);
        current = notices;
        options.publish(notices);
    };
    const apply = (batch, preserveCopy) => {
        const notifications = batch.notifications.map((notice) => {
            const previous = preserveCopy ? current.find(value => value.id === notice.id) : undefined;
            return previous === undefined ? notice : { ...notice, title: previous.title, body: previous.body, actions: previous.actions };
        });
        const foreground = current[0];
        const retained = foreground !== undefined && reported.has(foreground.id)
            ? notifications.find(notice => notice.id === foreground.id) ?? foreground
            : undefined;
        const at = Date.now();
        const candidates = notifications.filter(notice => !expired(notice.displayUntil, at));
        setCurrent(retained !== undefined && !expired(retained.displayUntil, at)
            ? [retained, ...candidates.filter(notice => notice.id !== retained.id)]
            : candidates);
    };
    async function refreshContent() {
        const scopeAtCall = scope;
        if (scopeAtCall === undefined || current.length === 0)
            return;
        const generation = ++contentGeneration;
        const requestedLocale = locale;
        const responses = await Promise.allSettled(current.map(async (notice) => options.readContent(notice.id, requestedLocale)));
        if (scope !== scopeAtCall || generation !== contentGeneration)
            return;
        if (responses.some(response => response.status === 'rejected'))
            console.error('[deepseek-account] notification content read failed');
        const updates = responses.flatMap(response => response.status === 'fulfilled' && response.value !== null ? [response.value] : []);
        setCurrent(current.map((notice) => {
            const update = updates.find(value => value.id === notice.id);
            return update == null ? notice : { ...notice, title: update.title, body: update.body, actions: update.actions };
        }));
    }
    async function runRead(pollAtRead) {
        const requestedLocale = locale;
        let batch;
        try {
            batch = await options.read(requestedLocale);
        }
        catch (_error) {
            if (poll !== pollAtRead)
                return;
            console.error('[deepseek-account] notification read failed; retaining cards and retrying on the next poll');
            batch = null;
        }
        if (poll !== pollAtRead)
            return;
        if (batch !== null) {
            pollAtRead.intervalMs = batch.nextPollAfterSeconds * 1_000;
            apply(batch, requestedLocale !== locale);
            if (requestedLocale !== locale)
                await refreshContent();
        }
        if (poll !== pollAtRead)
            return;
        pollAtRead.timer = setTimeout(() => { void runRead(pollAtRead); }, pollAtRead.intervalMs ?? options.pollIntervalMs());
    }
    const stopPolling = () => {
        if (poll?.timer !== undefined)
            clearTimeout(poll.timer);
        poll = undefined;
    };
    const restartPolling = () => {
        stopPolling();
        poll = {};
        return runRead(poll);
    };
    const report = async (id, event) => {
        const scopeAtReport = scope;
        if (scopeAtReport === undefined || current[0]?.id !== id || (event === 'displayed' && reported.has(id)))
            return;
        if (event === 'displayed')
            reported.add(id);
        try {
            await options.reportEvent(id, event);
        }
        catch (_error) {
            if (scope === scopeAtReport) {
                console.error('[deepseek-account] notification event report failed; keeping local state without retry', { event });
            }
        }
    };
    const endLifecycle = () => {
        if (scope === undefined)
            return;
        stopPolling();
        scope = undefined;
        contentGeneration++;
        reported.clear();
        setCurrent([]);
    };
    return {
        begin() {
            scope ??= {};
            void restartPolling();
        },
        end: endLifecycle,
        refresh() {
            if (scope === undefined)
                return Promise.resolve();
            return restartPolling();
        },
        async setLocale(value) {
            if (value === locale)
                return;
            locale = value;
            contentGeneration++;
            await refreshContent();
        },
        shown(id) {
            setCurrent(current.filter(notice => !expired(notice.displayUntil, Date.now())));
            if (current[0]?.id !== id)
                return;
            void report(id, 'displayed');
        },
        ctaClicked(id) {
            setCurrent(current.filter(notice => !expired(notice.displayUntil, Date.now())));
            if (current[0]?.id !== id)
                return;
            void report(id, 'cta_clicked');
        },
        dismiss(id) {
            setCurrent(current.filter(notice => !expired(notice.displayUntil, Date.now())));
            if (current[0]?.id !== id)
                return;
            void report(id, 'dismissed');
            setCurrent(current.slice(1).filter(notice => !expired(notice.displayUntil, Date.now())));
        },
    };
}
