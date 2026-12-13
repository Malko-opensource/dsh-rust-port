/// <reference types="react" preserve="true" />
import type { EngineStoreHandle } from "../../../../../../ported/packages/client/store/src/client/index.ts";
import type { RemoteFailure } from "../../../../../../gateway/declarations/packages/api/remotes/src/client/index.js";
import type { PaneId } from "../../../ui-dockkit/src/client/contract/types.js";
import type { WorkspaceDirectoryEntry } from "../../../../../../gateway/declarations/packages/api/workspace-files/src/types.js";
import type { SessionId } from "../../../../../../gateway/declarations/packages/core/session/src/types.js";
export declare const DEFAULT_NAVIGATOR_WIDTH = 260;
export declare const PUSH_FROM = 560;
export declare function navigatorGeometry(available: number | undefined, width: number): {
    readonly minimum: number;
    readonly maximum: number;
    readonly width: number;
};
export interface DirLevel {
    readonly entries: readonly WorkspaceDirectoryEntry[];
    readonly truncated: boolean;
}
export type LevelState = {
    readonly kind: 'loading';
} | {
    readonly kind: 'ready';
    readonly level: DirLevel;
    readonly failure?: RemoteFailure;
    readonly refreshing?: true;
} | {
    readonly kind: 'failed';
    readonly failure: RemoteFailure;
};
export interface FilesTreeState {
    autoRefresh: boolean;
    root: string;
    levels: Record<string, LevelState>;
    expanded: string[];
}
export type FilesSearchResult = {
    readonly kind: 'found';
    readonly query: string;
    readonly tree: FilesTreeState;
    readonly count: number;
    readonly truncated: boolean;
    readonly incomplete: boolean;
    readonly hiddenLeftOut: boolean;
    readonly excluded: boolean;
    readonly ignored: boolean;
} | {
    readonly kind: 'failed';
    readonly query: string;
    readonly failure: RemoteFailure;
};
export interface FilesSearchState {
    readonly pending: boolean;
    readonly result: FilesSearchResult | undefined;
}
export interface FilesPaneState {
    open: boolean | undefined;
    width: number;
    tree: FilesTreeState | undefined;
    query: string;
    searchBarOpen: boolean;
    search: FilesSearchState | undefined;
}
export interface FilesState {
    byPane: Record<PaneId, FilesPaneState>;
}
export declare function childPath(parent: string, name: string): string;
export interface TreeFileLocation {
    readonly ancestors: readonly {
        readonly parent: string;
        readonly path: string;
    }[];
    readonly current: string | undefined;
    readonly pending: boolean;
}
export declare function locateFile(tree: FilesTreeState, relativePath: string): TreeFileLocation;
export declare function relativeFileOf(address: string, sessionId: SessionId, root: string): string | undefined;
type FilesActions = {
    autoRefresh: (draft: FilesState, paneId: PaneId, enabled: boolean) => void;
    start: (draft: FilesState, paneId: PaneId, root: string) => void;
    loading: (draft: FilesState, paneId: PaneId, path: string) => void;
    loaded: (draft: FilesState, paneId: PaneId, path: string, level: DirLevel) => void;
    failed: (draft: FilesState, paneId: PaneId, path: string, failure: RemoteFailure) => void;
    toggled: (draft: FilesState, paneId: PaneId, path: string) => void;
    shown: (draft: FilesState, paneId: PaneId, open: boolean) => void;
    searchBarShown: (draft: FilesState, paneId: PaneId, open: boolean) => void;
    resized: (draft: FilesState, paneId: PaneId, width: number) => void;
    forget: (draft: FilesState, paneId: PaneId) => void;
    queried: (draft: FilesState, paneId: PaneId, query: string) => void;
    searching: (draft: FilesState, paneId: PaneId) => void;
    searched: (draft: FilesState, paneId: PaneId, result: FilesSearchResult) => void;
    searchToggled: (draft: FilesState, paneId: PaneId, path: string) => void;
};
export declare function createFilesStore(): EngineStoreHandle<FilesState, FilesActions>;
export type FilesStoreInstance = ReturnType<ReturnType<typeof createFilesStore>['create']>;
export {};
