import type { Context } from "../../../../../../gateway/declarations/vendor/cordis/src/index.js";
export { inject } from "../../../../../../client-modules/packages/experimental/frame-forwarding/src/client/mount.js";
export type { FrameContentView, FrameContentWindow, FrameMountOptions, FrameRxEvent } from "../../../../../../client-modules/packages/experimental/frame-forwarding/src/client/api.js";
export type { FrameDiscardedError, FrameFailureError, FrameForwardingClient, FrameForwardingFrame, FrameRx, } from "../../../../../../client-modules/packages/experimental/frame-forwarding/src/client/mount.js";
export declare function apply(ctx: Context): Promise<() => Promise<void>>;
