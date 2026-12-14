/// <reference types="react" preserve="true" />
import type {} from "../../../../../../client-types/packages/client/ui-renderer/src/client/index.js";
import type { ISessions, SessionReference } from "../../../../api/session-controller/src/client/contract/sessions.js";
import type { ResourceProvider } from "../../../../client/resources/src/client/contract.js";
import type { SessionId } from "../../../../../../gateway/declarations/packages/core/session/src/types.js";
export declare const SIDECHAT_ADDRESS = "dsh-resource://sidechat/session/";
declare module "../../../../../../client-types/packages/api/session-controller/src/client/index.js" {
    interface SessionReferenceSourceMap {
        sidechat: unknown;
    }
}
declare module "../../../../client/ui-slots/src/client/index.js" {
    interface ResourceProtocolMap {
        sidechat: SessionReference;
    }
}
export declare function sidechatAddress(id: SessionId): string;
export declare function parseSidechatAddress(address: string): SessionId | undefined;
export declare function sidechatResourceProvider(sessions: Pick<ISessions, 'retain'>): ResourceProvider<'sidechat'>;
