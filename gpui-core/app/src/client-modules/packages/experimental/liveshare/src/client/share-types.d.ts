import type { ViewerSessionMode } from "../../../../../../ported/packages/experimental/liveshare/src/client/viewer-capabilities.ts";
import type { ShareCapabilityGroup, ViewerPluginPolicy } from "../../../../../../gateway/declarations/packages/experimental/liveshare/src/share-api-types.js";
export type OfferedPlugin = ShareCapabilityGroup;
export type { ViewerPluginPolicy };
export interface OutgoingShare {
    readonly shareId: string;
    readonly sessionId?: string;
    readonly sessionIds?: readonly string[];
    readonly sessionTitle: string;
    readonly link: string;
    readonly createdAt: string;
    readonly sessionMode?: ViewerSessionMode;
    readonly allowsFork?: boolean;
    readonly viewerPlugins?: readonly ViewerPluginPolicy[];
    readonly viewerPluginAccess?: 'all' | 'none' | 'custom';
    readonly expiresAt?: string;
    readonly online: boolean;
    readonly reconnectStopped?: boolean;
    readonly access?: unknown;
}
export interface ShareAuditEntry {
    readonly id: string;
    readonly action: string;
    readonly createdAt: string;
    readonly actor?: string;
}
export interface ConfirmedShareAccess {
    readonly mode: 'open' | 'selected';
    readonly selectedCount: number;
    readonly deploymentCount: number;
}
export declare function readAccess(value: unknown): ConfirmedShareAccess | undefined;
export declare function readPluginAccess(value: unknown): 'all' | 'none' | 'custom';
export declare function readOfferedPlugins(value: unknown): readonly OfferedPlugin[];
export declare function readViewerPolicies(value: unknown): readonly ViewerPluginPolicy[];
