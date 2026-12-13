import type {} from "../../llm-retry/src/types.js";
import type { SessionEvent } from "../../../../../gateway/declarations/packages/core/session/src/types.js";
export interface TurnTokenUsageRoute {
    readonly provider: string;
    readonly model: string;
}
export interface TurnTokenUsage {
    readonly uncachedInputTokens: number;
    readonly outputTokens: number;
    readonly totalTokens: number;
    readonly cacheReadTokens?: number;
    readonly cacheWriteTokens?: number;
    readonly reasoningTokens?: number;
    readonly routes?: readonly TurnTokenUsageRoute[];
}
export declare function deriveTurnTokenUsage(events: readonly SessionEvent[]): TurnTokenUsage | undefined;
