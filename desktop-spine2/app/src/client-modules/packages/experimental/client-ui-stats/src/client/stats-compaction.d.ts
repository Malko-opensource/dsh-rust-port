import type {} from "../../../../../../client-types/packages/compaction/compaction/src/types.js";
import type { ConversationNodeDefinition } from "../../../../../../client-types/packages/client/ui-conversation/src/client/index.js";
import type { StatsCompactionMetrics, StatsCompactionState } from "./stats-contract.js";
type MatchEvent = Parameters<ConversationNodeDefinition['match']>[0];
export declare function compactionEventId(event: MatchEvent): string | null;
export declare function newCompactionState(event: MatchEvent): StatsCompactionState;
export declare function foldCompaction(state: StatsCompactionState, event: MatchEvent): StatsCompactionState;
export declare function compactionMetrics(state: StatsCompactionState): StatsCompactionMetrics;
export {};
