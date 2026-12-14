import type { FrameChannelState, FrameConnectionId, FrameFailureSource, FrameForwardingEvent, FrameForwardingFrameMetadata, FrameForwardingViewport, FrameRxId, FrameViewportResult } from "../../../../../../client-types/packages/experimental/frame-forwarding/src/types.js";
import type { FrameDiscardedError } from "./errors.js";
import type { FrameRx } from "../../../../../../client-types/packages/experimental/frame-forwarding/src/client/rx.js";
export interface FrameForwardingFrame {
    readonly image: VideoFrame;
    readonly metadata: FrameForwardingFrameMetadata;
}
export interface FrameForwardingFrameLease {
    readonly frame: VideoFrame;
    readonly metadata: FrameForwardingFrameMetadata;
    release(): void;
}
export interface FrameMountOptions {
    readonly visible?: boolean;
}
export interface FrameContentView {
    readonly x: number;
    readonly y: number;
    readonly scale: number;
}
export interface FrameContentWindow {
    readonly x: number;
    readonly y: number;
    readonly width: number;
    readonly height: number;
}
export type FrameRxEvent = {
    readonly kind: 'state';
    readonly channel: FrameChannelState;
} | {
    readonly kind: 'viewport';
    readonly viewport: FrameForwardingViewport;
} | {
    readonly kind: 'error';
    readonly connectionId: FrameConnectionId;
    readonly source: FrameFailureSource;
    readonly requestId?: string;
    readonly error: string;
} | {
    readonly kind: 'failure';
    readonly error: string;
} | {
    readonly kind: 'content';
    readonly submittedGeneration: number | undefined;
};
export interface FrameChannelReceiver {
    readonly onFrame: (lease: FrameForwardingFrameLease) => void;
    readonly onEvent: (event: FrameRxEvent) => void;
}
export interface FrameForwardingBridge {
    setViewport(rx: FrameRxId, viewport: FrameForwardingViewport): Promise<FrameViewportResult>;
    attach(rx: FrameRxId, receiver: FrameChannelReceiver): () => void;
    apply(event: FrameForwardingEvent): void;
    fail(message: string): void;
    dispose(): void;
}
export interface FrameForwardingClient {
    connect(rx: FrameRxId): FrameRx;
    discardReason(error: unknown): FrameDiscardedError['reason'] | undefined;
}
