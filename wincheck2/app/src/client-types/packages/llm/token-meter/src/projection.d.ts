import type { SessionProjectionSummaryExcluded } from "../../../../../gateway/declarations/packages/session/session-projection/src/types.js";
export interface TokenUsageProjection {
    uncachedInputTokens: number;
    outputTokens: number;
    cacheReadTokens: number;
    cacheWriteTokens: number;
}
export interface ContextPressureProjection {
    pressureTokens?: number;
    projectedTokens?: number;
    contextWindow?: number;
}
export interface ContextBreakdownProjection {
    systemTokens: number;
    toolsTokens: number;
    messageTokens: number;
}
declare module "../../../../../gateway/declarations/packages/session/session-projection/src/types.js" {
    interface SessionProjectionMap {
        tokenUsage: TokenUsageProjection;
        contextPressure: SessionProjectionSummaryExcluded<ContextPressureProjection>;
        contextBreakdown: SessionProjectionSummaryExcluded<ContextBreakdownProjection>;
    }
}
