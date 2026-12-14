/// <reference types="react" preserve="true" />
import type {} from "../../../../../../client-types/packages/client/ui-renderer/src/client/index.js";
import type { BoundActions } from "../../../../../../ported/packages/client/store/src/client/contract.ts";
import type { TabId } from "../../../ui-dockkit/src/client/contract/types.js";
import type { SessionId } from "../../../../../../gateway/declarations/packages/core/session/src/types.js";
import type { ReadDocumentBytes, ReadWorkspaceFilePage, SessionFile } from "./rpc.js";
import type { TextStore } from "./store.js";
import type { Resources } from "../../../resources/src/client/contract.js";
export interface TextInjected {
    readonly addResource: (tabId: TabId, address: string, signal: AbortSignal) => void;
    readonly setResources: (tabId: TabId, addresses: readonly string[], signal: AbortSignal) => void;
    readonly loadPage: (tabId: TabId, file: SessionFile, offset: number, signal: AbortSignal, observedVersion?: string) => void;
    readonly reloadPages: (tabId: TabId, file: SessionFile, signal: AbortSignal, observedVersion?: string) => void;
    readonly loadAll: (tabId: TabId, file: SessionFile, signal: AbortSignal, observedVersion?: string) => void;
    readonly reloadAll: (tabId: TabId, file: SessionFile, signal: AbortSignal, observedVersion?: string) => void;
    readonly prepareRenderer: (tabId: TabId, signal: AbortSignal, rendererId: string, observedVersion?: string, reload?: boolean) => void;
}
export declare function textFace(read: ReadWorkspaceFilePage, readAll: ReadDocumentBytes, resources: Resources): (sessionId: SessionId, actions: BoundActions<TextStore>) => TextInjected;
