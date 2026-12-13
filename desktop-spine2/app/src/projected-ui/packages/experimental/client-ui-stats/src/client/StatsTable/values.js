export const LOAD_OLDER_THRESHOLD = 64;

export function defaultTurnOpen(mode, turnNumber, latestTurn) {
    if (mode === 'all')
        return true;
    if (mode === 'none')
        return false;
    return turnNumber === latestTurn;
}

export function createViewState() {
    return { mode: 'newest', openTurns: {}, stepViews: {}, showTotals: false, showEvents: false, showContextDelta: false, contextMode: 'latest' };
}
