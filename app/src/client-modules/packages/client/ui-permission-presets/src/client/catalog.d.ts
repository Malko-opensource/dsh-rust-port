import type { Context as ClientContext } from "../../../../../../gateway/declarations/vendor/cordis/src/index.js";
import { type SnapshotStore } from "../../../../../../ported/packages/client/store/src/index.ts";
import type { PermissionCatalog } from "../../../../../../gateway/declarations/packages/interaction/permission-presets/src/client.js";
export interface PermissionCatalogState {
    value: PermissionCatalog | null;
}
export declare class PermissionCatalogDirectory {
    private readonly ctx;
    readonly store: SnapshotStore<PermissionCatalogState>;
    readonly invalidations: SnapshotStore<{
        count: number;
    }>;
    private readonly connection;
    private readonly stopCatalog;
    private readonly stopGeneration;
    private generationId;
    private initialized;
    private epoch;
    private pending;
    private failure;
    private disposed;
    constructor(ctx: ClientContext);
    private invalidate;
    refresh(): void;
    load(): Promise<PermissionCatalog>;
    dispose(): void;
    private syncGeneration;
    private startRead;
    private accepts;
}
