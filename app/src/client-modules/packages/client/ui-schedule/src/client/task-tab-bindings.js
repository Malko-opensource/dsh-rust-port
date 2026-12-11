const PREFIX = 'dsh.schedule.task-tab.v1.';
function isRecord(value) {
    return typeof value === 'object' && value !== null && !Array.isArray(value);
}
function entryOf(value) {
    if (!isRecord(value))
        return undefined;
    const { kind, contentId, sessionId, id } = value;
    if (typeof kind !== 'string' || typeof contentId !== 'string')
        return undefined;
    if (typeof sessionId !== 'string' || typeof id !== 'string')
        return undefined;
    return { kind, contentId, sessionId: sessionId, id: id };
}
function entriesOf(raw) {
    let parsed;
    try {
        parsed = JSON.parse(raw);
    }
    catch (_invalidJson) {
        return new Map();
    }
    if (!isRecord(parsed))
        return new Map();
    const entries = new Map();
    for (const [tabId, value] of Object.entries(parsed)) {
        const entry = entryOf(value);
        if (entry !== undefined)
            entries.set(tabId, entry);
    }
    return entries;
}
export class TaskTabBindings {
    liveTabIds;
    memory = new Map();
    constructor(liveTabIds) {
        this.liveTabIds = liveTabIds;
    }
    read(sessionId, page) {
        const entry = this.document(sessionId).get(page.id);
        if (entry === undefined)
            return undefined;
        if (entry.kind !== page.kind || entry.contentId !== page.contentId)
            return undefined;
        return { sessionId: entry.sessionId, id: entry.id };
    }
    dropMismatched(sessionId, page) {
        const entry = this.document(sessionId).get(page.id);
        if (entry === undefined || (entry.kind === page.kind && entry.contentId === page.contentId))
            return;
        this.forget(sessionId, page);
    }
    write(sessionId, page, target) {
        const entries = new Map(this.document(sessionId));
        entries.set(page.id, { kind: page.kind, contentId: page.contentId, ...target });
        this.store(sessionId, entries);
    }
    forget(sessionId, page) {
        const entries = new Map(this.document(sessionId));
        entries.delete(page.id);
        this.store(sessionId, entries);
    }
    clear() {
        this.memory.clear();
    }
    document(sessionId) {
        const cached = this.memory.get(sessionId);
        if (cached !== undefined)
            return cached;
        if (typeof localStorage === 'undefined')
            return new Map();
        let raw;
        try {
            raw = localStorage.getItem(PREFIX + sessionId);
        }
        catch (_storageUnavailable) {
            return new Map();
        }
        if (raw === null)
            return new Map();
        const entries = entriesOf(raw);
        this.memory.set(sessionId, entries);
        return entries;
    }
    store(sessionId, entries) {
        const live = this.liveTabIds?.(sessionId);
        const kept = live === undefined || live.length === 0
            ? entries
            : new Map([...entries].filter(([tabId]) => live.includes(tabId)));
        this.memory.set(sessionId, kept);
        if (typeof localStorage === 'undefined')
            return;
        try {
            const key = PREFIX + sessionId;
            if (kept.size === 0)
                localStorage.removeItem(key);
            else
                localStorage.setItem(key, JSON.stringify(Object.fromEntries(kept)));
        }
        catch (error) {
            console.error('Task tab binding persistence failed:', error);
        }
    }
}
