import type { StatsUsage } from "./stats-contract.js";
export declare function isNumber(value: unknown): value is number;
export declare function contextTokens(usage: StatsUsage | null): number | null;
export declare function outputTokens(usage: StatsUsage | null): number | null;
export declare function cacheReadTokens(usage: StatsUsage | null): number | null;
export declare function cacheWriteTokens(usage: StatsUsage | null): number | null;
export declare function cacheHitRate(usage: StatsUsage | null): number | null;
