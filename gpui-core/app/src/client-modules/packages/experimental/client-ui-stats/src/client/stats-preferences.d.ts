import type { SnapshotStore } from "../../../../../../ported/packages/client/store/src/client/index.ts";
import type { StatsPreferences } from "./stats-preferences-contract.js";
export type { StatsPreferences, ViewMode } from "./stats-preferences-contract.js";
export declare function createStatsPreferences(): SnapshotStore<StatsPreferences>;
