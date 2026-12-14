import type {} from "../../../../../../client-modules/packages/experimental/frame-forwarding/src/client/mount.js";
import type {} from "../../../../../../gateway/declarations/packages/experimental/client-ui-office-frame-forwarding/src/__generated_remote_client__.js";
import type { TypertClientRemote } from "../../../../../../gateway/declarations/packages/typert/protocol/src/types.js";
import type { FrameForwardingClient } from "../../../../../../client-modules/packages/experimental/frame-forwarding/src/client/api.js";
import type { SessionId } from "../../../../../../gateway/declarations/packages/core/session/src/types.js";
import type { OfficeDocumentGeometry, OfficeDocumentEvent, OfficeDocumentInfo, OfficeFrameReply, OfficeDocumentId, OfficeDocumentStatus, OfficeHeaderQuery, OfficeLoadingStage, OfficeOpenedDocument, OfficeOpenRequest, OfficePagePreviewReply, OfficePagePreviewRequest, OfficePaintRequest, OfficePresentationControl, OfficeQueryResult, OfficeReconnectResult, OfficeReconnectTrigger, OfficeSelectionCommand, OfficeSelectionFormat, OfficeSelectionInput, OfficeSelectionText, OfficeViewport, OfficeRetentionFrame } from "../../../../../../gateway/declarations/packages/experimental/client-ui-office-frame-forwarding/src/types.js";
import { FrameForwardingOfficeSession, type OfficePlaybackControl } from "../../../../../../client-modules/packages/experimental/client-ui-office-frame-forwarding/src/client/frame-forwarding.js";
export type OfficePreviewRemote = TypertClientRemote['officePreview'];
export interface OfficeViewEvent {
    readonly documentId: OfficeDocumentId;
    readonly event: OfficeDocumentEvent['event'] | {
        readonly kind: 'expired';
    } | {
        readonly kind: 'lease';
        readonly connected: boolean;
    } | {
        readonly kind: 'channel';
        readonly state: OfficeChannelState;
        readonly message?: string;
    };
}
export interface OfficeLeaseStream extends AsyncIterable<{
    value: OfficeRetentionFrame;
    accept(): void;
}> {
    dispose(): Promise<void>;
}
export interface OfficeDocumentActions {
    info(): Promise<OfficeDocumentGeometry>;
    part(part: number): Promise<OfficeDocumentGeometry & {
        info: OfficeDocumentInfo;
    }>;
    viewport(value: OfficeViewport): Promise<OfficeDocumentStatus>;
    values(query: OfficeHeaderQuery): Promise<OfficeQueryResult>;
    pagePreview(value: OfficePagePreviewRequest): Promise<OfficePagePreviewReply>;
    presentation(control: OfficePresentationControl): Promise<OfficeDocumentStatus>;
    playback(session: FrameForwardingOfficeSession, control: OfficePlaybackControl, signal?: AbortSignal): Promise<OfficeDocumentStatus | undefined>;
    input(value: OfficeSelectionInput): Promise<OfficeDocumentStatus>;
    command(value: OfficeSelectionCommand): Promise<OfficeDocumentStatus>;
    selection(mime: OfficeSelectionFormat): Promise<OfficeSelectionText>;
}
export interface OfficeOpenFields extends OfficeOpenRequest {
    readonly sessionId: SessionId;
}
export type OfficeChannelState = 'recovering' | 'reconnected' | 'paused' | 'unavailable';
export declare class OfficeChannelError extends Error {
    readonly state: 'paused' | 'unavailable';
    constructor(state: 'paused' | 'unavailable', message: string);
}
export type OfficeRenderStop = 'recovering' | 'paused' | 'fallback';
export declare class OfficeConnection {
    private readonly frames;
    private readonly remote;
    private readonly lease;
    private readonly leases;
    private readonly native;
    private readonly recovering;
    private readonly operationTimeouts;
    private failure;
    private pending;
    private readonly views;
    private disposed;
    readonly listeners: Set<(event: OfficeViewEvent) => void>;
    constructor(frames: FrameForwardingClient, remote: OfficePreviewRemote, lease: (documentId: OfficeDocumentId, disconnected: () => void) => OfficeLeaseStream);
    ownView(release: () => Promise<void>): (() => Promise<void>) | undefined;
    dispose(): Promise<void>;
    dispatch(event: OfficeViewEvent): void;
    failAll(error: Error): void;
    private throwIfFailed;
    open(fields: OfficeOpenFields, progress?: (stage: OfficeLoadingStage) => void): Promise<OfficeOpenedDocument>;
    private retain;
    document(identify: () => OfficeDocumentId, schedule?: <T>(work: () => Promise<T>) => Promise<T>, update?: (info: OfficeDocumentInfo) => void): OfficeDocumentActions;
    release(documentId: OfficeDocumentId, state?: 'open' | 'expired'): Promise<void>;
    private releaseFailedOpen;
    requestFrame(documentId: OfficeDocumentId, value: Omit<OfficePaintRequest, 'frame'>, generation: number): Promise<OfficeFrameReply | undefined>;
    private onSession;
    frameForwardingSession(documentId: OfficeDocumentId): FrameForwardingOfficeSession | undefined;
    engineViewportStale(error: unknown): boolean;
    renderStop(error: unknown): OfficeRenderStop;
    frameWaitExpired(error: unknown): boolean;
    recover(documentId: OfficeDocumentId, trigger: OfficeReconnectTrigger): Promise<OfficeReconnectResult>;
    private dispatchChannel;
    private attachReply;
    private bounded;
}
