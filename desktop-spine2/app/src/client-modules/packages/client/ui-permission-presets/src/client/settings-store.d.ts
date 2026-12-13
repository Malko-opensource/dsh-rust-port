import type { Context as ClientContext } from "../../../../../../gateway/declarations/vendor/cordis/src/index.js";
import type { SettingsNamespaceView } from "../../../../../../gateway/declarations/packages/api/remotes/src/client/index.js";
import { type SnapshotStore } from "../../../../../../ported/packages/client/store/src/index.ts";
import type { SettingsDescribeFace } from "../../../../../../client-types/packages/client/ui-settings/src/client/index.js";
import type { PermissionCatalog } from "../../../../../../gateway/declarations/packages/interaction/permission-presets/src/client.js";
import type { PermissionCatalogDirectory } from "./catalog.js";
export declare const PERMISSION_SETTINGS_NS = "permission";
export interface PermissionDefaultOption {
    id: string;
    label: string;
}
export interface PermissionSettingsState {
    status: 'idle' | 'loading' | 'ready' | 'saving' | 'unavailable' | 'error';
    error: string | null;
    writable: boolean;
    currentValue: string;
    options: readonly PermissionDefaultOption[];
    revision: number;
}
export declare function permissionDefaultOf(view: SettingsNamespaceView, catalog: PermissionCatalog): {
    currentValue: string;
    options: PermissionDefaultOption[];
};
export declare class PermissionPresetSettingsController {
    private readonly describeFace;
    private readonly ctx;
    private readonly catalog;
    readonly store: SnapshotStore<PermissionSettingsState>;
    private following;
    private followingCatalog;
    private saving;
    private disposed;
    constructor(describeFace: SettingsDescribeFace, ctx: ClientContext, catalog: Pick<PermissionCatalogDirectory, 'store' | 'load'>);
    load(): Promise<void>;
    select(preset: string): Promise<void>;
    dispose(): void;
    private derive;
    private fail;
}
