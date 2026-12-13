import type { ContextMode } from "../../../../../../client-types/packages/experimental/client-ui-stats/src/client/stats-aggregate.js";
export type ViewMode = 'newest' | 'all' | 'none';
export interface StatsPreferences {
    readonly mode: ViewMode;
    readonly showTotals: boolean;
    readonly showEvents: boolean;
    readonly showContextDelta: boolean;
    readonly contextMode: ContextMode;
}
