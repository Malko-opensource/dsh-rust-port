/// <reference types="react" preserve="true" />
import type { RemoteFailure } from "../../../../../../gateway/declarations/packages/api/remotes/src/client/index.js";
import type { EngineStoreHandle } from "../../../../../../ported/packages/client/store/src/client/index.ts";
import type { TabId } from "../../../ui-dockkit/src/client/contract/types.js";
import type { WorkspaceFileText } from "../../../../../../gateway/declarations/packages/api/workspace-files/src/types.js";
import type { DocumentFileBytes } from "./rpc.js";
import type { DocumentLoadMode } from "../../../../../../ported/packages/client/ui-sidebar-documentpreview/src/client/document/registry.ts";
export interface TextPage {
    readonly text: string;
    readonly lines: number;
}
export interface TextTabState {
    autoRefresh: boolean;
    resourcesDirty: boolean;
    rendererId?: string;
    mode?: DocumentLoadMode;
    contentRendererId?: string;
    loadRevision: number;
    complete?: DocumentFileBytes;
    version: string | undefined;
    observedVersion: string | undefined;
    pages: Record<number, TextPage>;
    eof: boolean;
    loading: boolean;
    failure: RemoteFailure | undefined;
    scrollTop: number;
    wrap: boolean;
    revision: number | undefined;
}
export interface TextState {
    byTab: Record<TabId, TextTabState>;
}
export declare function fresh(): TextTabState;
type TextActions = {
    toggledAutoRefresh: (draft: TextState, tabId: TabId) => void;
    resourceChanged: (draft: TextState, tabId: TabId) => void;
    selected: (draft: TextState, tabId: TabId, rendererId: string | undefined) => void;
    loading: (draft: TextState, tabId: TabId, mode?: DocumentLoadMode, observedVersion?: string, contentRendererId?: string) => void;
    rendered: (draft: TextState, tabId: TabId, revision: number, version: string) => void;
    rendererFailed: (draft: TextState, tabId: TabId, revision: number) => void;
    complete: (draft: TextState, tabId: TabId, file: DocumentFileBytes) => void;
    page: (draft: TextState, tabId: TabId, page: WorkspaceFileText) => void;
    failed: (draft: TextState, tabId: TabId, failure: RemoteFailure) => void;
    reset: (draft: TextState, tabId: TabId) => void;
    scrolled: (draft: TextState, tabId: TabId, scrollTop: number) => void;
    toggledWrap: (draft: TextState, tabId: TabId) => void;
    navigated: (draft: TextState, tabId: TabId, revision: number) => void;
    forget: (draft: TextState, tabId: TabId) => void;
};
export declare function createTextStore(): EngineStoreHandle<TextState, TextActions>;
export type TextStore = ReturnType<typeof createTextStore>;
export {};
