import type {} from "../../../../../../gateway/declarations/packages/api/remotes/src/client/index.js";
import type {} from "../../../../../../gateway/declarations/packages/experimental/cua/src/__generated_remote_client__.js";
import type { Context } from "../../../../../../gateway/declarations/vendor/cordis/src/index.js";
import type { RemoteResult } from "../../../../../../gateway/declarations/packages/typert/protocol/src/index.js";
import { type SnapshotStore } from "../../../../../../ported/packages/client/store/src/index.ts";
import type { CuaApplicationId, CuaApplicationState, CuaSystemPermission, CuaSystemPermissionState } from "../../../../../../gateway/declarations/packages/experimental/cua/src/access-types.js";
interface PermissionData {
    windowsProvider: boolean;
    system: CuaSystemPermissionState;
    applications: CuaApplicationState;
    icons: Record<string, string>;
}
interface Query<T> {
    value: T | null;
    busy: boolean;
    error: string | null;
}
export type PermissionView = {
    [K in keyof PermissionData]: Query<PermissionData[K]>;
} & {
    busy: boolean;
    changing: boolean;
    toast: {
        id: number;
        kind: 'requested' | 'opened' | 'revoked' | 'retryAllowed';
    } | {
        id: number;
        kind: 'failed';
        message: string;
    } | null;
};
export interface PermissionFace {
    hooks: {
        cuaPermissions: SnapshotStore<PermissionView>;
    };
    refresh: () => void;
    request: (permission: CuaSystemPermission) => void;
    openSettings: (permission: CuaSystemPermission) => void;
    revoke: (id: CuaApplicationId) => void;
    retryApproval: (id: CuaApplicationId) => void;
    dismissToast: () => void;
}
export declare class PermissionController {
    private readonly remote;
    private readonly locale;
    private readonly windowsProvider;
    readonly state: SnapshotStore<PermissionView>;
    private tail;
    private reads;
    private closed;
    private epoch;
    private sequence;
    constructor(remote: Context['remote']['cuaAccess'], locale: () => string, windowsProvider: () => Promise<RemoteResult<boolean>>);
    face(): PermissionFace;
    setChanging(changing: boolean): void;
    dispose(): Promise<void>;
    private enqueue;
    private read;
}
export {};
