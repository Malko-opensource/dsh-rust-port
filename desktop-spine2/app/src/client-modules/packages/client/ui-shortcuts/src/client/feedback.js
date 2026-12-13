export function shortcutReadFailure(config, runtime, t) {
    const location = t(runtime === 'desktop' ? 'desktop-document' : 'web-document');
    const reload = t(runtime === 'desktop' ? 'desktop-reload' : 'web-reload');
    return `${t(config.error ?? 'read', { location, reload })} ${t(config.usingDefaults ? 'using-defaults' : 'using-accepted')}`;
}
export function shortcutFailure(result, catalog, t, runtime) {
    if (result.status === 'unreadable')
        return shortcutReadFailure(result.snapshot, runtime, t);
    return result.issue ? t(result.issue) : result.status === 'conflict'
        ? t('conflict', { commands: result.conflicts?.map(id => catalog.find(row => row.id === id)?.label ?? id).join(', ') ?? '' })
        : t(result.status);
}
