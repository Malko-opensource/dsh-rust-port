import type {} from "../../../../../../gateway/declarations/packages/experimental/frame-forwarding/src/__generated_remote_client__.js";
import type { Context } from "../../../../../../gateway/declarations/vendor/cordis/src/index.js";
import type { SharedTextureClientExport } from "../../../../shared-texture/shared-texture/src/client/index.js";
import type { TypertClientRemote } from "../../../../../../gateway/declarations/packages/typert/protocol/src/index.js";
import type { FrameRxId } from "../../../../../../client-types/packages/experimental/frame-forwarding/src/types.js";
import { FrameDiscardedError } from "./errors.js";
import { FrameRx } from "../../../../../../client-types/packages/experimental/frame-forwarding/src/client/rx.js";
import type { FrameForwardingClient } from "./api.js";
export type FrameForwardingRemote = TypertClientRemote['frameForwarding'];
export declare class FrameForwardingClientService implements FrameForwardingClient {
    private readonly bridge;
    constructor(ctx: Context, textures: SharedTextureClientExport);
    connect(rx: FrameRxId): FrameRx;
    discardReason(error: unknown): FrameDiscardedError['reason'] | undefined;
}
