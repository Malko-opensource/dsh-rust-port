import type {} from "../../../../../../gateway/declarations/packages/api/remotes/src/client/index.js";
import type {} from "../../../../shared-texture/shared-texture/src/client/index.js";
import type { Context } from "../../../../../../gateway/declarations/vendor/cordis/src/index.js";
import type { TypertRemoteContribution } from "../../../../../../gateway/declarations/packages/typert/protocol/src/index.js";
import type { FrameForwardingClient } from "./api.js";
export type { FrameForwardingClient, FrameForwardingFrame, FrameMountOptions } from "./api.js";
export type { FrameRx } from "../../../../../../client-types/packages/experimental/frame-forwarding/src/client/rx.js";
export type { FrameDiscardedError, FrameFailureError } from "./errors.js";
export declare const inject: string[];
export declare function mountFrameForwarding(ctx: Context, contribution: TypertRemoteContribution): Promise<() => Promise<void>>;
declare module "../../../../../../gateway/declarations/vendor/cordis/src/index.js" {
    interface Context {
        frameForwarding: FrameForwardingClient;
    }
}
