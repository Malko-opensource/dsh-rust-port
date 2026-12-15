import type { RemoteResult } from "../../../../../../gateway/declarations/packages/typert/protocol/src/index.js";
import type { AddShareSessionsRequest, CreatedShare, CreateShareRequest, OwnerIdentityRequest, OwnerIdentityStatus, OwnerRelayState, OwnerShareList, ReconnectShareRequest, RelayConnectivityView, RelayPublishView, SetRelayRequest, SetShareCapabilitiesRequest, ShareAudit, ShareAuditRequest, ShareCapabilities, ShareCapabilityOffers, SharePermissions, ShareSessions, StopShareRequest, StopShareResult, TestPublishRequest, UpdateSharePermissionsRequest } from "../../../../../../gateway/declarations/packages/experimental/liveshare/src/share-api-types.js";
export interface OwnerShares {
    create(request: CreateShareRequest): Promise<RemoteResult<CreatedShare>>;
    addSessions(request: AddShareSessionsRequest): Promise<RemoteResult<ShareSessions>>;
    list(): Promise<RemoteResult<OwnerShareList>>;
    stop(request: StopShareRequest): Promise<RemoteResult<StopShareResult>>;
    reconnect(request: ReconnectShareRequest): Promise<RemoteResult<void>>;
    updatePermissions(request: UpdateSharePermissionsRequest): Promise<RemoteResult<SharePermissions>>;
    setCapabilities(request: SetShareCapabilitiesRequest): Promise<RemoteResult<ShareCapabilities>>;
    capabilities(): Promise<RemoteResult<ShareCapabilityOffers>>;
    relay(): Promise<RemoteResult<OwnerRelayState>>;
    setRelay(request: SetRelayRequest): Promise<RemoteResult<OwnerRelayState>>;
    identity(request: OwnerIdentityRequest): Promise<RemoteResult<OwnerIdentityStatus>>;
    audit(request: ShareAuditRequest): Promise<RemoteResult<ShareAudit>>;
    testRelay(): Promise<RemoteResult<RelayConnectivityView>>;
    testPublish(request: TestPublishRequest): Promise<RemoteResult<RelayPublishView>>;
}
