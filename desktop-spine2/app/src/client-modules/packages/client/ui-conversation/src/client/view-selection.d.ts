import type { ViewTab } from "./contract/views.js";
export declare const DEFAULT_VIEW_ID = "chat";
export declare const TRAJECTORY_VIEW_ID = "trajectory";
export declare function resolveActiveView(tabs: readonly ViewTab[], selectedId: string | null): ViewTab | undefined;
