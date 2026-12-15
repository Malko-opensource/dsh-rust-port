import type { Branded } from "../../../util/brand/src/index.js";
import type { FrameRxId } from "../../frame-forwarding/src/types.js";
declare module "../../../../../gateway/declarations/packages/typert/protocol/src/index.js" {
    interface RemoteErrorDetailsMap {
        'office/document-expired': Record<string, never>;
        'office/frame-retry': {
            readonly reason: 'stale' | 'credit-timeout';
        };
    }
}
export type OfficeDocumentId = Branded<'OfficeDocumentId'>;
export type OfficeClientId = Branded<'OfficeClientId'>;
export type OfficeRenderBackend = 'ganesh' | 'graphite';
export type OfficeLoadingStage = 'fonts' | 'engine' | 'document';
export interface OfficeOpenRequest {
    readonly address: string;
    readonly owner: Branded<'TabId'>;
    readonly revision: number;
    readonly path: string;
}
export interface Rect {
    readonly x: number;
    readonly y: number;
    readonly width: number;
    readonly height: number;
}
export interface OfficeViewport extends Rect {
    readonly pixelSize: number;
    readonly twipSize: number;
}
export interface OfficeDocumentInfo {
    readonly documentType: 'text' | 'spreadsheet' | 'presentation';
    readonly width: number;
    readonly height: number;
    readonly part: number;
    readonly rectangles: string;
    readonly parts: readonly {
        readonly index: number;
        readonly name: string;
    }[];
    readonly renderBackend: OfficeRenderBackend;
}
export interface OfficeNativeView {
    readonly rx: FrameRxId;
    readonly frameTimeoutMs: number;
}
export interface OfficePreviewAvailability {
    readonly local: boolean;
}
export interface OfficeDocumentStatus {
    readonly documentId: OfficeDocumentId;
    readonly nativeView?: OfficeNativeView;
    readonly failed?: string;
}
export interface OfficeDocumentGeometry extends OfficeDocumentStatus {
    readonly info?: OfficeDocumentInfo;
}
export type OfficeReconnectTrigger = 'automatic' | 'user';
export type OfficeReconnectResult = {
    readonly outcome: 'reconnected';
    readonly status: OfficeDocumentStatus;
} | {
    readonly outcome: 'limited';
} | {
    readonly outcome: 'unavailable';
    readonly reason: string;
};
export interface OfficeOpenedDocument extends OfficeDocumentStatus {
    readonly info: OfficeDocumentInfo;
    readonly format: 'docx' | 'xlsx' | 'pptx';
    readonly version: string;
    readonly rendering: {
        readonly operationTimeoutMs: number;
        readonly overscanViewports: number;
        readonly reanchorHysteresis: number;
        readonly zoomSettleMs: number;
        readonly creditRetryLimit: number;
        readonly maxPagePreviewBytes: number;
    };
}
export type OfficeOpenProgress = {
    readonly kind: 'stage';
    readonly stage: OfficeLoadingStage;
} | {
    readonly kind: 'opened';
    readonly document: OfficeOpenedDocument;
};
export interface OfficeFrameRequest {
    readonly generation: number;
}
export interface OfficePaintRequest extends Rect {
    readonly part?: number;
    readonly pixelWidth: number;
    readonly pixelHeight: number;
    readonly frame: OfficeFrameRequest;
}
export interface OfficeFrameReply extends OfficeDocumentStatus {
    readonly width: number;
    readonly height: number;
}
export interface OfficePagePreviewRequest extends Rect {
    readonly part?: number;
    readonly pixelWidth: number;
    readonly pixelHeight: number;
}
export interface OfficePagePreviewReply extends OfficeDocumentStatus {
    readonly width: number;
    readonly height: number;
    readonly rgba: Uint8Array;
}
export interface OfficeHeaderQuery {
    readonly command: 'ViewRowColumnHeaders';
    readonly area: Rect;
}
export interface OfficeQueryResult {
    readonly value: string;
}
export type OfficePresentationControl = {
    readonly action: 'start';
    readonly pixelWidth: number;
    readonly pixelHeight: number;
    readonly part: number;
} | {
    readonly action: 'resize';
    readonly pixelWidth: number;
    readonly pixelHeight: number;
} | {
    readonly action: 'next' | 'previous' | 'stop';
} | {
    readonly action: 'pause';
    readonly paused: boolean;
} | {
    readonly action: 'stream';
    readonly enabled: boolean;
    readonly streamId: string;
    readonly generation: number;
};
export type OfficeSelectionFormat = 'text/plain;charset=utf-8' | 'text/html';
export interface OfficeSelectionText extends OfficeDocumentStatus {
    readonly text: string;
}
export interface OfficeSelectionCommand {
    readonly command: 'SelectAll' | 'GoToStartOfDoc' | 'GoToEndOfDoc' | 'GoToCell' | 'Copy';
    readonly arguments: Readonly<Record<string, {
        readonly type: 'string' | 'boolean' | 'long' | 'short' | 'float';
        readonly value: string | number | boolean;
    }>>;
}
export type OfficeSelectionInput = {
    readonly op: 'mouse';
    readonly type: 0 | 1 | 2;
    readonly x: number;
    readonly y: number;
    readonly count: number;
    readonly buttons: number;
    readonly modifiers: number;
} | {
    readonly op: 'key';
    readonly type: 0 | 1;
    readonly character: number;
    readonly key: number;
};
export type OfficeEngineEvent = {
    readonly kind: 'callback';
    readonly type: number;
    readonly payload: string;
} | {
    readonly kind: 'presentation';
    readonly part: number;
    readonly ended: boolean;
} | {
    readonly kind: 'failure';
    readonly error: string;
};
export interface OfficeDocumentEvent extends OfficeDocumentStatus {
    readonly event: OfficeEngineEvent;
}
export interface OfficeRetentionFrame {
    readonly presentation?: Extract<OfficeEngineEvent, {
        kind: 'presentation';
    }>;
}
