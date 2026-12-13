export function isNumber(value) {
    return typeof value === 'number' && Number.isFinite(value);
}
function reported(usage) {
    return usage !== null
        && (usage.inputTokens !== undefined || usage.outputTokens !== undefined
            || usage.cacheReadTokens !== undefined || usage.cacheWriteTokens !== undefined);
}
export function contextTokens(usage) {
    if (!reported(usage))
        return null;
    return (usage.inputTokens ?? 0) + (usage.cacheReadTokens ?? 0) + (usage.cacheWriteTokens ?? 0);
}
export function outputTokens(usage) {
    return reported(usage) ? usage.outputTokens ?? null : null;
}
export function cacheReadTokens(usage) {
    return usage?.cacheReadTokens ?? null;
}
export function cacheWriteTokens(usage) {
    return usage?.cacheWriteTokens ?? null;
}
export function cacheHitRate(usage) {
    const context = contextTokens(usage);
    if (context === null || context <= 0)
        return null;
    const read = cacheReadTokens(usage);
    if (read === null)
        return null;
    return Math.min(1, read / context);
}
