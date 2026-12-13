/// <reference types="react" preserve="true" />
import type { BoundActions } from "../../../../../../../ported/packages/client/store/src/client/contract.ts";
import type { TabId } from "../../../../../../../client-modules/packages/client/ui-dockkit/src/client/contract/types.js";
import type { SessionId } from "../../../../../../../gateway/declarations/packages/core/session/src/types.js";
import type { RemoteFailure } from "../../../../../../../gateway/declarations/packages/api/remotes/src/client/index.js";
import type { SessionFile, ReadDocumentBytes } from "../../../../../../../client-modules/packages/client/ui-sidebar-documentpreview/src/client/rpc.js";
import type { OfficeStore } from "./store.js";
export interface OfficeLoadInjected {
    readonly load: (tabId: TabId, revision: number, file: SessionFile, signal: AbortSignal, loaded: (version: string) => void, failed: () => void) => void;
}
export declare function officeFace(read: ReadDocumentBytes, describeFailure: (failure: RemoteFailure | {
    readonly message: string;
}) => string): (sessionId: SessionId, actions: BoundActions<OfficeStore>) => OfficeLoadInjected;
