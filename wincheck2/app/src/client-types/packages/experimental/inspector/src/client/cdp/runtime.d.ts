import type { ClientRuntimeCapability, ClientRuntimeRequestFrame, ClientRuntimeResponseFrame } from "../../shared/bridge/messages/runtime/index.js";
import type { ClientRemoteObjectHandle, ClientRuntimeRequestId, ClientRuntimeSessionId } from "../../../../../../../client-modules/packages/experimental/inspector/src/shared/bridge/ids.js";
import type { RuntimeConsoleBackendEvent, RuntimeConsoleType, RuntimeStackTrace } from "../../shared/cdp/index.js";
import { type ClientScriptKeyResolver } from "../../../../../../../client-modules/packages/experimental/inspector/src/client/cdp/stack.js";
export declare function runtimeBridgeCapability(origin: string): ClientRuntimeCapability;
export interface ClientRuntimeLimits {
    readonly maxObjectsPerSession: number;
    readonly maxPropertiesPerResult: number;
    readonly maxResponseBytes: number;
}
export declare class ClientRuntimeExecutor {
    private readonly limits;
    private readonly resolveScript;
    private readonly sessions;
    private readonly responseAllocations;
    constructor(limits: ClientRuntimeLimits, resolveScript?: ClientScriptKeyResolver);
    execute(frame: ClientRuntimeRequestFrame, signal?: AbortSignal, deferObjectCommit?: boolean): Promise<ClientRuntimeResponseFrame>;
    acknowledge(sessionId: ClientRuntimeSessionId, requestId: ClientRuntimeRequestId): void;
    cancel(sessionId: ClientRuntimeSessionId, requestId: ClientRuntimeRequestId): void;
    closeSession(sessionId: ClientRuntimeSessionId): void;
    releaseObjectGroup(sessionId: ClientRuntimeSessionId, group: string): void;
    consoleEvent(sessionId: ClientRuntimeSessionId, type: RuntimeConsoleType, values: readonly unknown[], timestamp: number, stackTrace?: RuntimeStackTrace): RuntimeConsoleBackendEvent<ClientRemoteObjectHandle> | undefined;
    exceptionEvent(sessionId: ClientRuntimeSessionId, error: unknown, timestamp: number, stackTrace?: RuntimeStackTrace): RuntimeConsoleBackendEvent<ClientRemoteObjectHandle> | undefined;
    reset(): void;
    private session;
}
