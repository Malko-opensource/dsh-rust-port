export function selectedProvider(catalog) {
    return catalog?.providers.find(provider => provider.id === catalog.selection.providerId);
}
export function localProvider(catalog) {
    return catalog?.providers.find(provider => provider.location === 'host-local');
}
export function canRecord(provider) {
    const phase = provider?.preparation.phase;
    return phase === 'ready' || phase === 'standby' || phase === 'waking';
}
const needsSignIn = (provider) => provider.preparation.phase === 'unavailable';
export function voiceGuidance(catalog, connected) {
    const provider = selectedProvider(catalog);
    if (!connected || catalog === null || provider === undefined)
        return 'unavailable';
    if (canRecord(provider))
        return null;
    if (provider.location === 'cloud' && needsSignIn(provider))
        return 'sign-in';
    if (provider.location !== 'host-local' || provider.preparation.phase !== 'unprepared')
        return 'unavailable';
    const signInWouldHelp = catalog.selection.mode === 'auto' && catalog.providers.some(row => row.location === 'cloud' && needsSignIn(row));
    return signInWouldHelp ? 'install-or-sign-in' : 'install';
}
export function providerLabel(provider, t) {
    return t(provider.location === 'cloud' ? 'providerCloud' : 'providerLocal', { name: provider.name });
}
export function offeredLanguages(catalog, order) {
    const listed = new Set(catalog?.providers.flatMap(provider => provider.languages));
    return [...order.filter(code => listed.has(code)), ...[...listed].filter(code => !order.includes(code))];
}
