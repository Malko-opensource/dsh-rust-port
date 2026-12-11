import type { ClientSourceRequestId, ClientSourceSessionId, InspectorSourceGeneration, InspectorSourceId } from "../../../../../../../../../client-modules/packages/experimental/inspector/src/shared/bridge/ids.js";
import { INSPECTOR_PROTOCOL_VERSION } from "../../../../../../../../../client-modules/packages/experimental/inspector/src/shared/bridge/version.js";
import type { ClientSourceCommand, ClientSourceError, ClientSourceResult } from "./commands.js";
export interface ClientSourcesCapability {
    readonly type: 'client-sources';
}
export interface ClientSourceRequestFrame {
    readonly v: typeof INSPECTOR_PROTOCOL_VERSION;
    readonly t: 'client-sources/request';
    readonly sourceId: InspectorSourceId;
    readonly generation: InspectorSourceGeneration;
    readonly sessionId: ClientSourceSessionId;
    readonly requestId: ClientSourceRequestId;
    readonly command: ClientSourceCommand;
}
export interface ClientSourceResponseFrame {
    readonly v: typeof INSPECTOR_PROTOCOL_VERSION;
    readonly t: 'client-sources/response';
    readonly sourceId: InspectorSourceId;
    readonly generation: InspectorSourceGeneration;
    readonly sessionId: ClientSourceSessionId;
    readonly requestId: ClientSourceRequestId;
    readonly outcome: {
        readonly ok: true;
        readonly result: ClientSourceResult;
    } | {
        readonly ok: false;
        readonly error: ClientSourceError;
    };
}
export interface ClientSourceSessionClosedFrame {
    readonly v: typeof INSPECTOR_PROTOCOL_VERSION;
    readonly t: 'client-sources/session-closed';
    readonly sourceId: InspectorSourceId;
    readonly generation: InspectorSourceGeneration;
    readonly sessionId: ClientSourceSessionId;
}
export declare function parseClientSourcesCapability(value: unknown): ClientSourcesCapability;
export declare function parseClientSourceRequestFrame(value: Record<string, unknown>): ClientSourceRequestFrame;
export declare function parseClientSourceResponseFrame(value: Record<string, unknown>): ClientSourceResponseFrame;
export declare function parseClientSourceSessionClosedFrame(value: Record<string, unknown>): ClientSourceSessionClosedFrame;
