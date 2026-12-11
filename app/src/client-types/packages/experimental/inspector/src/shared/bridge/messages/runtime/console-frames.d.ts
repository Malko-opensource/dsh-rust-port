import type { ClientRemoteObjectHandle, ClientRuntimeSessionId, InspectorSourceGeneration, InspectorSourceId } from "../../../../../../../../../client-modules/packages/experimental/inspector/src/shared/bridge/ids.js";
import type { RuntimeConsoleBackendEvent } from "../../../cdp/index.js";
import { INSPECTOR_PROTOCOL_VERSION } from "../../../../../../../../../client-modules/packages/experimental/inspector/src/shared/bridge/version.js";
export interface ClientConsoleCapability {
    readonly type: 'client-console';
}
export interface ClientConsoleEnableFrame {
    readonly v: typeof INSPECTOR_PROTOCOL_VERSION;
    readonly t: 'client-console/enable';
    readonly sourceId: InspectorSourceId;
    readonly generation: InspectorSourceGeneration;
    readonly sessionId: ClientRuntimeSessionId;
}
export interface ClientConsoleDisableFrame {
    readonly v: typeof INSPECTOR_PROTOCOL_VERSION;
    readonly t: 'client-console/disable';
    readonly sourceId: InspectorSourceId;
    readonly generation: InspectorSourceGeneration;
    readonly sessionId: ClientRuntimeSessionId;
}
export interface ClientConsoleEventFrame {
    readonly v: typeof INSPECTOR_PROTOCOL_VERSION;
    readonly t: 'client-console/event';
    readonly sourceId: InspectorSourceId;
    readonly generation: InspectorSourceGeneration;
    readonly sessionId: ClientRuntimeSessionId;
    readonly event: RuntimeConsoleBackendEvent<ClientRemoteObjectHandle>;
}
export declare function parseClientConsoleCapability(value: unknown): ClientConsoleCapability;
export declare function parseClientConsoleControlFrame(value: Record<string, unknown>): ClientConsoleEnableFrame | ClientConsoleDisableFrame;
export declare function parseClientConsoleEventFrame(value: Record<string, unknown>): ClientConsoleEventFrame;
