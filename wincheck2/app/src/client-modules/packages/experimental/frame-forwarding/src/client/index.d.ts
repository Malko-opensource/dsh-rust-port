import type { Context } from "../../../../../../gateway/declarations/vendor/cordis/src/index.js";
export { inject } from "./mount.js";
export type { FrameContentView, FrameContentWindow, FrameMountOptions, FrameRxEvent } from "./api.js";
export type { FrameDiscardedError, FrameFailureError, FrameForwardingClient, FrameForwardingFrame, FrameRx, } from "./mount.js";
export declare function apply(ctx: Context): Promise<() => Promise<void>>;
