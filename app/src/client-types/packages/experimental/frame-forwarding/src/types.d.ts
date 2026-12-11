import type { Branded, BrandedNumber } from "../../../util/brand/src/index.js";
export type FrameRxId = Branded<'FrameRxId'>;
export type FrameConnectionId = BrandedNumber<'FrameConnectionId'>;
export interface FrameForwardingViewport {
    readonly version: number;
    readonly width: number;
    readonly height: number;
    readonly deviceScaleFactor: number;
    readonly visible: boolean;
}
export interface FrameForwardingFrameMetadata {
    readonly rx: FrameRxId;
    readonly connectionId: FrameConnectionId;
    readonly requestId: string;
    readonly frameId: number;
    readonly generation: number;
    readonly revision: number;
    readonly width: number;
    readonly height: number;
}
export interface FrameForwardingCapabilities {
    readonly supported: boolean;
    readonly reason?: string;
}
export type FrameChannelCloseCause = 'closed' | 'lost' | 'failed';
export type FrameChannelState = {
    readonly state: 'idle';
} | {
    readonly state: 'connected';
    readonly connectionId: FrameConnectionId;
    readonly viewportVersion?: number;
} | {
    readonly state: 'closed';
    readonly cause: FrameChannelCloseCause;
    readonly reason: string;
};
export type FrameFailureSource = 'producer' | 'presentation';
export interface FrameChannelSnapshot {
    readonly rx: FrameRxId;
    readonly sequence: number;
    readonly channel: FrameChannelState;
}
export type FrameForwardingEvent = {
    readonly kind: 'snapshot';
    readonly channels: readonly FrameChannelSnapshot[];
} | ({
    readonly kind: 'state';
} & FrameChannelSnapshot) | {
    readonly kind: 'error';
    readonly rx: FrameRxId;
    readonly connectionId: FrameConnectionId;
    readonly source: FrameFailureSource;
    readonly requestId?: string;
    readonly error: string;
};
export type FrameViewportResult = {
    readonly applied: true;
    readonly connectionId: FrameConnectionId;
} | {
    readonly applied: false;
    readonly reason: 'no-producer';
} | {
    readonly applied: false;
    readonly reason: 'stale-viewport';
    readonly currentVersion: number;
};
