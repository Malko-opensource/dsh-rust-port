import type { TrackProductEvent } from "../../../product-analytics/src/client/index.js";
import type { ModelCatalogFailure, ModelProviderGroup, ModelSelection, SessionSelectModelValue } from "../../../../../../gateway/declarations/packages/api/session-controller/src/types.js";
import type { SubagentAddress } from "../../../../../../gateway/declarations/packages/subagent/subagent/src/client.js";
import type { SessionId } from "../../../../../../gateway/declarations/packages/api/remotes/src/client/index.js";
import type { RemoteResult } from "../../../../../../gateway/declarations/packages/typert/protocol/src/index.js";
import type { ObservableSnapshot, SnapshotStore } from "../../../../../../ported/packages/client/store/src/index.ts";
import type { ModelCatalogDirectory } from "./catalog.js";
export interface ModelDirectoryState {
    current: ModelSelection | null;
    retainedEffort?: string;
    routable: boolean | null;
    groups: readonly ModelProviderGroup[];
    failures: readonly ModelCatalogFailure[];
    status: 'idle' | 'loading' | 'ready' | 'selecting' | 'error';
    pending: ModelSelection | null;
    error: string | null;
}
export declare function modelSelectable(address: SubagentAddress | undefined): boolean;
export declare class ModelDirectory {
    private readonly selectModel;
    private readonly sessionId;
    private readonly address;
    private readonly catalog;
    private readonly projected;
    private readonly isBlank;
    private readonly track?;
    readonly store: SnapshotStore<ModelDirectoryState>;
    private generation;
    private disposed;
    private readonly unsubscribeCatalog;
    private readonly unsubscribeSelection;
    constructor(selectModel: (selection: ModelSelection) => Promise<RemoteResult<SessionSelectModelValue>>, sessionId: SessionId, address: () => SubagentAddress | undefined, catalog: ModelCatalogDirectory, projected: ObservableSnapshot<unknown>, isBlank: () => boolean, track?: TrackProductEvent);
    load(): Promise<ModelDirectoryState>;
    select(selection: ModelSelection): Promise<RemoteResult<void>>;
    resetConnected(): void;
    dispose(): void;
    private assertAvailable;
    private syncInputs;
}
