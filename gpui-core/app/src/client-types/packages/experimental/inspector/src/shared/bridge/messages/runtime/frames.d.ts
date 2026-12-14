import type { ClientRuntimeRequestId, ClientRuntimeSessionId, InspectorSourceGeneration, InspectorSourceId } from "../../../../../../../../../client-modules/packages/experimental/inspector/src/shared/bridge/ids.js";
import { INSPECTOR_PROTOCOL_VERSION } from "../../../../../../../../../client-modules/packages/experimental/inspector/src/shared/bridge/version.js";
import type { ClientRuntimeCommand, ClientRuntimeError, ClientRuntimeResult } from "./commands.js";
export interface ClientRuntimeCapability {
    readonly type: 'client-runtime';
    readonly origin: string;
}
export interface ClientRuntimeRequestFrame {
    readonly v: typeof INSPECTOR_PROTOCOL_VERSION;
    readonly t: 'client-runtime/request';
    readonly sourceId: InspectorSourceId;
    readonly generation: InspectorSourceGeneration;
    readonly sessionId: ClientRuntimeSessionId;
    readonly requestId: ClientRuntimeRequestId;
    readonly command: ClientRuntimeCommand;
}
export interface ClientRuntimeCancelFrame {
    readonly v: typeof INSPECTOR_PROTOCOL_VERSION;
    readonly t: 'client-runtime/cancel';
    readonly sourceId: InspectorSourceId;
    readonly generation: InspectorSourceGeneration;
    readonly sessionId: ClientRuntimeSessionId;
    readonly requestId: ClientRuntimeRequestId;
}
export interface ClientRuntimeResponseAcknowledgedFrame {
    readonly v: typeof INSPECTOR_PROTOCOL_VERSION;
    readonly t: 'client-runtime/response-acknowledged';
    readonly sourceId: InspectorSourceId;
    readonly generation: InspectorSourceGeneration;
    readonly sessionId: ClientRuntimeSessionId;
    readonly requestId: ClientRuntimeRequestId;
}
export interface ClientRuntimeResponseFrame {
    readonly v: typeof INSPECTOR_PROTOCOL_VERSION;
    readonly t: 'client-runtime/response';
    readonly sourceId: InspectorSourceId;
    readonly generation: InspectorSourceGeneration;
    readonly sessionId: ClientRuntimeSessionId;
    readonly requestId: ClientRuntimeRequestId;
    readonly outcome: {
        readonly ok: true;
        readonly result: ClientRuntimeResult;
    } | {
        readonly ok: false;
        readonly error: ClientRuntimeError;
    };
}
export interface ClientRuntimeSessionClosedFrame {
    readonly v: typeof INSPECTOR_PROTOCOL_VERSION;
    readonly t: 'client-runtime/session-closed';
    readonly sourceId: InspectorSourceId;
    readonly generation: InspectorSourceGeneration;
    readonly sessionId: ClientRuntimeSessionId;
}
export declare function parseClientRuntimeCapability(value: unknown): ClientRuntimeCapability;
export declare function parseClientRuntimeRequestFrame(value: Record<string, unknown>): ClientRuntimeRequestFrame;
export declare function parseClientRuntimeCancelFrame(value: Record<string, unknown>): ClientRuntimeCancelFrame;
export declare function parseClientRuntimeResponseAcknowledgedFrame(value: Record<string, unknown>): ClientRuntimeResponseAcknowledgedFrame;
export declare function parseClientRuntimeResponseFrame(value: Record<string, unknown>): ClientRuntimeResponseFrame;
export declare function parseClientRuntimeSessionClosedFrame(value: Record<string, unknown>): ClientRuntimeSessionClosedFrame;
