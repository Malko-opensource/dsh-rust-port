import type { SharedTextureClientExport } from "../../../../shared-texture/shared-texture/src/client/index.js";
import type { RemoteResult } from "../../../../../../gateway/declarations/packages/typert/protocol/src/index.js";
import type { FrameForwardingViewport, FrameRxId, FrameViewportResult } from "../../../../../../client-types/packages/experimental/frame-forwarding/src/types.js";
import type { FrameForwardingBridge } from "./api.js";
export interface FrameForwardingRemote {
    viewport(rx: FrameRxId, viewport: FrameForwardingViewport): Promise<RemoteResult<FrameViewportResult>>;
}
export declare function adaptFrameForwardingBridge(textures: SharedTextureClientExport, remote: FrameForwardingRemote): FrameForwardingBridge;
