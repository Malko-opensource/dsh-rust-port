import type { FrameContentView, FrameRx } from "../../../frame-forwarding/src/client/index.js";
import type { OfficeDocumentStatus, OfficePresentationControl } from "../../../../../../gateway/declarations/packages/experimental/client-ui-office-frame-forwarding/src/types.js";
export declare class OfficeFrameTimeoutError extends Error {
    constructor(message: string);
}
export type OfficePlaybackControl = Extract<OfficePresentationControl, {
    action: 'resize' | 'stream';
}>;
export interface FrameForwardingOfficePlayback {
    ready: Promise<void>;
    resize(width: number, height: number): Promise<void>;
    stop(): Promise<void>;
}
export declare class FrameForwardingOfficeSession {
    readonly rx: FrameRx;
    readonly frameTimeoutMs: number;
    private unmount;
    private mountFailure;
    private closing;
    private mountVersion;
    private surfaceVisible;
    private trimming;
    private detachPlayback;
    constructor(rx: FrameRx, frameTimeoutMs: number);
    private syncVisible;
    mount(element: HTMLElement, failure: (error: Error) => void, visible?: boolean): () => void;
    setVisible(visible: boolean): void;
    setContentView(view: FrameContentView): void;
    ready(signal?: AbortSignal): Promise<void>;
    trim(signal?: AbortSignal): Promise<void>;
    private waitViewport;
    startPlayback(element: HTMLElement, send: (control: OfficePlaybackControl, signal?: AbortSignal) => Promise<OfficeDocumentStatus | undefined>, failure: (error: Error) => void, waiting: (value: boolean) => void, visible?: boolean): FrameForwardingOfficePlayback;
    close(): Promise<void>;
}
