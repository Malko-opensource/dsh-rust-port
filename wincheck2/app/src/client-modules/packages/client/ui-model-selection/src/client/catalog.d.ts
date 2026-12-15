import type { Context as ClientContext } from "../../../../../../gateway/declarations/vendor/cordis/src/index.js";
import type { ModelCatalog, ModelSelection, ModelProviderGroup } from "../../../../../../gateway/declarations/packages/api/remotes/src/client/index.js";
import { type SnapshotStore } from "../../../../../../ported/packages/client/store/src/index.ts";
export interface ModelCatalogState {
    value: ModelCatalog | null;
    status: 'idle' | 'loading' | 'ready' | 'error';
    error: string | null;
}
export declare class ModelCatalogDirectory {
    private readonly ctx;
    readonly store: SnapshotStore<ModelCatalogState>;
    private readonly reasoning;
    reasoningFor(selection: ModelSelection): ModelProviderGroup['models'][number]['reasoning'];
    private generation;
    private inflight;
    constructor(ctx: ClientContext);
    load(): Promise<ModelCatalog>;
    private invalidate;
    refresh(): void;
    resetGeneration(): void;
}
