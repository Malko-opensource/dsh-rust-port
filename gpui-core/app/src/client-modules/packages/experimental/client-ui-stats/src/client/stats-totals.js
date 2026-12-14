export function totalsFromProjections(stats, usage) {
    if (stats === undefined || usage === undefined)
        return null;
    const context = usage.uncachedInputTokens + usage.cacheReadTokens + usage.cacheWriteTokens;
    const active = stats.steps === 0 ? null : stats.llmMs + stats.toolMs;
    return {
        turnCount: stats.turns,
        stepCount: stats.steps,
        context: stats.steps === 0 ? null : context,
        output: stats.steps === 0 ? null : usage.outputTokens,
        cacheHit: context > 0 ? Math.min(1, usage.cacheReadTokens / context) : null,
        cacheRead: stats.steps === 0 ? null : usage.cacheReadTokens,
        cacheWrite: stats.steps === 0 ? null : usage.cacheWriteTokens,
        cacheContext: stats.steps === 0 ? null : context,
        ttft: stats.ttftSteps === 0 ? null : stats.ttftMs,
        ttftPending: 0,
        model: stats.steps === 0 ? null : stats.llmMs,
        modelPending: 0,
        tps: stats.steps > 0 && stats.decodeMs > 0 ? stats.decodeTokens / (stats.decodeMs / 1_000) : null,
        tool: stats.steps === 0 ? null : stats.toolMs,
        toolPending: 0,
        toolWall: stats.steps === 0 ? null : stats.toolMs,
        wall: active,
    };
}
