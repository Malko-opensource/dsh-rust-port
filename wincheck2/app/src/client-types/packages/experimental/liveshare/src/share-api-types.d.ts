import type { JsonValue } from "../../../../../gateway/declarations/packages/util/values/src/index.js";
export type OwnerIdentityState = 'verified' | 'expired' | 'unverified' | 'relay-unsupported';
export interface ClaimOutcome {
    readonly claimed: number;
    readonly skipped: number;
}
export interface OwnerIdentityStatus {
    readonly state: OwnerIdentityState;
    readonly relay: string;
    readonly displayName?: string;
    readonly subjectId?: string;
    readonly avatarUrl?: string;
    readonly expiresAt?: string;
    readonly renewed?: boolean;
    readonly claim?: ClaimOutcome;
}
export interface ShareAccessSelection {
    readonly providerId: string;
    readonly tenantId: string;
    readonly subjectId: string;
    readonly identityKey: string;
}
export interface ShareAccess {
    readonly mode: 'open' | 'selected';
    readonly selected: readonly ShareAccessSelection[];
    readonly deploymentAllowedSubjectIds: readonly string[];
    readonly shareAllowedSubjectIds: readonly string[];
    readonly broadenedByDeploymentSubjects: boolean;
    readonly identityKeyAcl: true;
}
export interface ShareCapabilityGroup {
    readonly plugin: string;
    readonly package?: string;
    readonly titles?: Readonly<Record<string, string>>;
    readonly endpoints: readonly string[];
    readonly descriptions?: Readonly<Record<string, string>>;
}
export type ViewerPluginAccess = 'all' | 'none' | 'custom';
export interface ViewerPluginPolicy {
    readonly plugin: string;
    readonly mode: 'all' | 'none' | 'selected';
    readonly endpoints?: readonly string[];
}
export interface OwnerShareView {
    readonly shareId: string;
    readonly sessionId: string;
    readonly sessionIds: readonly string[];
    readonly sessionTitle: string;
    readonly link: string;
    readonly createdAt: string;
    readonly expiresAt?: string;
    readonly allowsFork: boolean;
    readonly sessionMode: 'view' | 'write';
    readonly viewerPluginAccess?: ViewerPluginAccess;
    readonly viewerPlugins: readonly ViewerPluginPolicy[];
    readonly online: boolean;
    readonly reconnectStopped?: boolean;
    readonly access?: ShareAccess;
}
export interface OwnerShareList {
    readonly shares: readonly OwnerShareView[];
}
export interface CreateShareRequest {
    readonly sessionId: string;
    readonly sessionTitle?: string;
    readonly accessMode?: 'open' | 'selected';
    readonly ttlMinutes?: number;
    readonly allowedSubjectIds?: readonly string[];
    readonly allowsFork?: boolean;
    readonly sessionMode?: 'view' | 'write';
}
export interface CreatedShare {
    readonly link: string;
    readonly shareId: string;
    readonly sessionId: string;
    readonly sessionIds: readonly string[];
    readonly sessionMode: 'view' | 'write';
    readonly access: ShareAccess;
}
export interface AddShareSessionsRequest {
    readonly shareId: string;
    readonly sessionIds: readonly string[];
}
export interface ShareSessions {
    readonly shareId: string;
    readonly sessionIds: readonly string[];
}
export interface ReconnectShareRequest {
    readonly shareId: string;
}
export interface StopShareRequest {
    readonly shareId: string;
}
export interface StopShareResult {
    readonly ok: true;
    readonly relay?: 'unreachable';
}
export interface UpdateSharePermissionsRequest {
    readonly shareId: string;
    readonly sessionMode?: 'view' | 'write';
    readonly allowsFork?: boolean;
    readonly ttlMinutes?: number | null;
}
export interface SharePermissions {
    readonly shareId: string;
    readonly sessionMode: 'view' | 'write';
    readonly allowsFork: boolean;
    readonly expiresAt?: string;
}
export interface SetShareCapabilitiesRequest {
    readonly shareId: string;
    readonly viewerPluginAccess?: ViewerPluginAccess;
    readonly viewerPlugins?: readonly ViewerPluginPolicy[];
}
export interface ShareCapabilities {
    readonly shareId: string;
    readonly viewerPluginAccess: ViewerPluginAccess;
    readonly viewerPlugins: readonly ViewerPluginPolicy[];
}
export interface ShareCapabilityOffers {
    readonly capabilities: readonly ShareCapabilityGroup[];
}
export interface OwnerRelayState {
    readonly configured?: string;
    readonly override?: string;
    readonly effective?: string;
}
export interface SetRelayRequest {
    readonly relayUrl: string | null;
}
export interface OwnerIdentityRequest {
    readonly relay?: string;
}
export interface RelayConnectivityView {
    readonly ok: boolean;
    readonly httpReachable: boolean;
    readonly blocking: boolean;
    readonly error?: string;
}
export interface TestPublishRequest {
    readonly sessionId: string;
}
export interface RelayPublishView {
    readonly ok: boolean;
    readonly blocking: boolean;
    readonly error?: string;
}
export interface ShareAuditRequest {
    readonly shareId: string;
}
export interface ShareAuditEntryView {
    readonly id: string;
    readonly action: string;
    readonly createdAt: string;
    readonly actor?: string;
    readonly detail?: JsonValue;
}
export interface ShareAudit {
    readonly events: readonly ShareAuditEntryView[];
}
declare module "../../../../../gateway/declarations/packages/typert/protocol/src/index.js" {
    interface RemoteErrorDetailsMap {
        'liveshareShares/share-not-found': {
            readonly shareId: string;
        };
        'liveshareShares/share-expired': {
            readonly shareId: string;
        };
        'liveshareShares/missing-share-id': Record<string, never>;
        'liveshareShares/missing-session-ids': Record<string, never>;
        'liveshareShares/workspace-unavailable': Record<string, never>;
        'liveshareShares/session-workspace-unknown': {
            readonly sessionId: string;
        };
        'liveshareShares/session-workspace-mismatch': {
            readonly sessionId: string;
            readonly workspaceId: string;
        };
        'liveshareShares/missing-session-id': Record<string, never>;
        'liveshareShares/missing-permission': Record<string, never>;
        'liveshareShares/invalid-access-mode': Record<string, never>;
        'liveshareShares/invalid-ttl': Record<string, never>;
        'liveshareShares/invalid-allows-fork': Record<string, never>;
        'liveshareShares/invalid-session-mode': Record<string, never>;
        'liveshareShares/invalid-capabilities': Record<string, never>;
        'liveshareShares/invalid-relay': {
            readonly relay: string;
        };
        'liveshareShares/invalid-relay-url': Record<string, never>;
        'liveshareShares/relay-url-required': Record<string, never>;
        'liveshareShares/owner-login-required': {
            readonly identity: OwnerIdentityStatus;
        };
        'liveshareShares/relay-upgrade-required': {
            readonly identity: OwnerIdentityStatus;
        };
        'liveshareShares/relay-unavailable': {
            readonly relay: string;
            readonly reason?: string;
        };
        'liveshareShares/owner-state-unavailable': Record<string, never>;
        'liveshareShares/owner-state-held': Record<string, never>;
        'liveshareShares/unknown-plugin': {
            readonly plugin: string;
        };
        'liveshareShares/endpoint-not-offered': {
            readonly plugin: string;
            readonly endpoint: string;
        };
        'liveshareShares/audit-unavailable': {
            readonly relay: string;
            readonly status?: number;
            readonly contentType?: string;
            readonly body?: string;
        };
    }
}
