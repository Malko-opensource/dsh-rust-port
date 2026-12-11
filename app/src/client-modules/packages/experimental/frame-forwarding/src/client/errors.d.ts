import type { FrameFailureSource } from "../../../../../../client-types/packages/experimental/frame-forwarding/src/types.js";
export declare class FrameDiscardedError extends Error {
    readonly reason: 'cancelled' | 'closed' | 'lost';
    constructor(reason: 'cancelled' | 'closed' | 'lost');
}
export declare class FrameFailureError extends Error {
    readonly source: FrameFailureSource;
    constructor(source: FrameFailureSource, message: string);
}
