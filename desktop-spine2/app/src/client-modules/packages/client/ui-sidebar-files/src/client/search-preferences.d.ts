import type { SnapshotStore } from "../../../../../../ported/packages/client/store/src/index.ts";
import type { HostObservable } from "../../../ui-slots/src/client/index.js";
import { type WorkspaceSearchPreferences } from "../../../../../../ported/packages/client/ui-sidebar-files/src/client/search-rules.ts";
export declare const SEARCH_PREFERENCES_KEY = "dsh.sidebar-files.workspace-search.v1";
export declare function workspaceKey(cwd: string): string;
export interface WorkspaceSearchPreferenceBook {
    readonly source: (cwd: string) => HostObservable<WorkspaceSearchPreferences>;
    readonly update: (cwd: string, patch: Partial<WorkspaceSearchPreferences>) => void;
}
export declare function createSearchPreferenceBook(store: SnapshotStore<unknown>): WorkspaceSearchPreferenceBook;
