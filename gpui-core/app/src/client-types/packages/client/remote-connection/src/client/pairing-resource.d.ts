/// <reference types="react" preserve="true" />
import type {} from "../../../ui-renderer/src/client/index.js";
import type {} from "../../../../../../gateway/declarations/packages/client/remote-connection/src/__generated_remote_client__.js";
import type { Context } from "../../../../../../gateway/declarations/vendor/cordis/src/context.js";
import type { ResourceProvider } from "../../../../../../client-modules/packages/client/resources/src/client/contract.js";
import type { PairingRequestId, PairingRequestsValue } from "../../../../../../gateway/declarations/packages/client/remote-connection/src/types.js";
declare module "../../../../../../client-modules/packages/client/ui-slots/src/client/index.js" {
    interface ResourceProtocolMap {
        'device-pairing': PairingRequestsValue;
    }
}
declare module "../../../../../../gateway/declarations/packages/typert/protocol/src/index.js" {
    interface RemoteErrorDetailsMap {
        'pairing/read-failed': {};
    }
}
export declare function requestsResource(remote: Pick<Context['remote']['remoteConnection'], 'pairingRequests'>): {
    provider: ResourceProvider<'device-pairing'>;
    confirmed(id: PairingRequestId): Promise<void>;
};
