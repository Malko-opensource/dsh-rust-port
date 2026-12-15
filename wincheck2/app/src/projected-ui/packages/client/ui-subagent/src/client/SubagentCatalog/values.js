export function treeItems(root) {
    return Array.from(root.querySelectorAll('[role="treeitem"]:not([aria-disabled="true"])'));
}

export function entryName(entry) {
    return entry.mode === 'continuable' || entry.mode === 'external' ? entry.name ?? entry.id : entry.id;
}

export function completedEntry(entry, summary) {
    return entry.mode !== 'external' && entry.activity === 'inactive'
        && summary?.projectionValues?.subagentTiming?.lastTurnCompleted === true;
}

export function catalogProgress(entries, summaries, t) {
    let completed = 0;
    let active = 0;
    let inactive = 0;
    let external = 0;
    for (const entry of entries) {
        if (entry.mode === 'external')
            external++;
        else if (entry.activity === 'running')
            active++;
        else if (completedEntry(entry, summaries[entry.id]))
            completed++;
        else
            inactive++;
    }
    return [
        ...completed > 0 ? [t('progress.completed', { count: completed })] : [],
        ...active > 0 ? [t('progress.active', { count: active })] : [],
        ...inactive > 0 ? [t('progress.inactive', { count: inactive })] : [],
        ...external > 0 ? [t('progress.external', { count: external })] : [],
    ].join('\u2002·\u2002');
}

export function deriveCatalogs(projections, summaries, statuses) {
    return Object.fromEntries(Object.entries(projections).map(([id, snapshot]) => {
        const projected = snapshot.values.subagentCatalog;
        const state = snapshot.state === 'idle'
            ? projected === undefined ? 'idle' : 'ready'
            : snapshot.state === 'migration-required' && projected !== undefined ? 'ready' : snapshot.state;
        return [id, {
                state,
                error: snapshot.error,
                entries: (projected ?? []).map(entry => ({
                    ...entry,
                    activity: (statuses.get(entry.id)?.running ?? summaries[entry.id]?.running) === true
                        ? 'running' : 'inactive',
                })),
            }];
    }));
}

export function progressOf(catalog, summaries, t) {
    return catalogProgress(catalog.entries, summaries, t);
}

export function levelPreparer(prepareCatalog) {
    return (sessionId) => {
        void prepareCatalog(sessionId).catch((error) => {
            console.error('[ui-subagent] catalog discovery failed:', error);
        });
    };
}
