export function rowChecks(entry) {
    if (entry.state === undefined || entry.tone === 'merged' || entry.tone === 'closed')
        return 'none';
    return entry.state.checksRollup;
}
