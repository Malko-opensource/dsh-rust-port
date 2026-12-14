import type { ClientRemoteObjectHandle, ClientRuntimeSessionId } from "../../shared/bridge/ids.js";
import type { ClientConsoleCapability } from "../../../../../../../client-types/packages/experimental/inspector/src/shared/bridge/messages/runtime/index.js";
import type { RuntimeConsoleBackendEvent } from "../../../../../../../client-types/packages/experimental/inspector/src/shared/cdp/index.js";
import type { ClientRuntimeExecutor } from "../../../../../../../client-types/packages/experimental/inspector/src/client/cdp/runtime.js";
import { type ClientScriptKeyResolver } from "./stack.js";
export declare function consoleBridgeCapability(): ClientConsoleCapability;
export type ClientConsoleSink = (sessionId: ClientRuntimeSessionId, event: RuntimeConsoleBackendEvent<ClientRemoteObjectHandle>) => void;
export declare class ClientConsoleObserver {
    private readonly runtime;
    private readonly sink;
    private readonly resolveScript;
    private readonly sessions;
    private readonly installed;
    private active;
    private closed;
    constructor(runtime: ClientRuntimeExecutor, sink: ClientConsoleSink, resolveScript?: ClientScriptKeyResolver);
    enable(sessionId: ClientRuntimeSessionId): void;
    disable(sessionId: ClientRuntimeSessionId): void;
    close(): void;
    reset(): void;
    private install;
    private uninstall;
    private readonly onError;
    private readonly onUnhandledRejection;
    private captureConsole;
    private captureException;
    private deliver;
}
