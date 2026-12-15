export function formatDuration(ms, t) {
    const s = ms / 1_000;
    if (s < 60)
        return t('duration.compactSeconds', { seconds: Math.round(s * 10) / 10 });
    const whole = Math.round(s);
    return t('duration.compactMinutes', {
        minutes: Math.floor(whole / 60),
        seconds: whole % 60,
    });
}

export function billedInputTokens(usage) {
    return usage.uncachedInputTokens + usage.cacheReadTokens + usage.cacheWriteTokens;
}
