import { changedSearchPreferences, defaultSearchPreferences, readSearchPreferences, } from "../../../../../../ported/packages/client/ui-sidebar-files/src/client/search-rules.ts";
export const SEARCH_PREFERENCES_KEY = 'dsh.sidebar-files.workspace-search.v1';
export function workspaceKey(cwd) {
    const trimmed = cwd.replace(/[/\\]+$/, '');
    if (trimmed === '')
        return cwd.slice(0, 1);
    if (/^[A-Za-z]:$/.test(trimmed) && cwd.length > trimmed.length)
        return cwd.slice(0, 3);
    return trimmed;
}
function storedEntry(stored, key) {
    if (typeof stored !== 'object' || stored === null || Array.isArray(stored) || !Object.hasOwn(stored, key))
        return undefined;
    return Object.getOwnPropertyDescriptor(stored, key)?.value;
}
export function createSearchPreferenceBook(store) {
    const sources = new Map();
    const source = (cwd) => {
        const key = workspaceKey(cwd);
        const known = sources.get(key);
        if (known !== undefined)
            return known;
        let seen;
        const created = {
            getSnapshot: () => {
                const raw = storedEntry(store.getSnapshot(), key);
                if (seen === undefined || seen.raw !== raw) {
                    seen = { raw, preferences: raw === undefined ? defaultSearchPreferences() : readSearchPreferences(raw) };
                }
                return seen.preferences;
            },
            subscribe: listener => store.subscribe(listener),
        };
        sources.set(key, created);
        return created;
    };
    return {
        source,
        update(cwd, patch) {
            const preferences = { ...source(cwd).getSnapshot(), ...patch };
            const key = workspaceKey(cwd);
            const stored = store.getSnapshot();
            const entries = typeof stored === 'object' && stored !== null && !Array.isArray(stored)
                ? Object.entries(stored).filter(([name]) => name !== key)
                : [];
            const changed = changedSearchPreferences(preferences);
            if (changed !== undefined)
                entries.push([key, changed]);
            store.set(Object.fromEntries(entries));
        },
    };
}
