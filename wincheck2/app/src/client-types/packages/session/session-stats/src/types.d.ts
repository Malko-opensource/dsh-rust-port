import type { SessionProjectionSummaryExcluded } from "../../../../../gateway/declarations/packages/session/session-projection/src/types.js";
export {};
export interface SessionStatsProjection {
    turns: number;
    steps: number;
    llmMs: number;
    toolMs: number;
    ttftMs: number;
    ttftSteps: number;
    decodeMs: number;
    decodeTokens: number;
}
declare module "../../../../../gateway/declarations/packages/session/session-projection/src/types.js" {
    interface SessionProjectionMap {
        sessionStats: SessionProjectionSummaryExcluded<SessionStatsProjection>;
    }
}
