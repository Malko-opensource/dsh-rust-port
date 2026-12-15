import type { StatsStepMetrics, StatsTurnMetrics, StatsViewNode } from "../../../../../../client-modules/packages/experimental/client-ui-stats/src/client/stats-contract.js";
export declare function aggregateTurn(turn: number, steps: readonly StatsStepMetrics[]): StatsTurnMetrics;
export declare function buildTurns(nodes: Iterable<StatsViewNode>): StatsTurnMetrics[];
export type ContextMode = 'latest' | 'cumulative';
export interface StatsTotals {
    readonly turnCount: number;
    readonly stepCount: number;
    readonly context: number | null;
    readonly output: number | null;
    readonly cacheHit: number | null;
    readonly cacheRead: number | null;
    readonly cacheWrite: number | null;
    readonly cacheContext: number | null;
    readonly ttft: number | null;
    readonly ttftPending: number;
    readonly model: number | null;
    readonly modelPending: number;
    readonly tps: number | null;
    readonly tool: number | null;
    readonly toolPending: number;
    readonly toolWall: number | null;
    readonly wall: number | null;
}
export declare function turnContext(turn: StatsTurnMetrics, mode: ContextMode): number | null;
export declare function aggregateTotals(turns: readonly StatsTurnMetrics[]): StatsTotals;
