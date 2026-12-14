import type { Translate } from "../../../../ui-slots/src/client/index.js";
export type ClockTranslate = Translate<'clock.md' | 'clock.ymd'>;
export type RunDurationTranslate = Translate<'duration.secondUnit' | 'duration.minuteUnit' | 'duration.hourUnit'>;
export declare const LIVE_RUN_CLOCK_INTERVAL_MS = 1000;
export declare function startOfLocalDay(ms: number): number;
export declare function msUntilNextLocalMidnight(ms: number): number;
export interface RunDurationPart {
    readonly text: string;
    readonly numeric: boolean;
}
export declare function formatRunDuration(ms: number, t: RunDurationTranslate): RunDurationPart[];
export declare function formatTokensPerSecond(tps: number): string;
export declare function formatMessageClock(time: number, t: ClockTranslate, now?: number): string;
