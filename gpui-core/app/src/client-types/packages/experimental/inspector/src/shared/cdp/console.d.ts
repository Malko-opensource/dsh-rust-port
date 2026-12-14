import type { RuntimeRemoteObject } from "./remote-object.js";
import type { RuntimeExceptionDetails, RuntimeStackTrace } from "./errors.js";
export type RuntimeConsoleType = 'log' | 'debug' | 'info' | 'error' | 'warning' | 'dir' | 'dirxml' | 'table' | 'trace' | 'clear' | 'startGroup' | 'startGroupCollapsed' | 'endGroup' | 'assert' | 'profile' | 'profileEnd' | 'count' | 'timeEnd';
export interface RuntimeConsoleEvent<Handle extends string> {
    readonly type: RuntimeConsoleType;
    readonly arguments: readonly RuntimeRemoteObject<Handle>[];
    readonly timestamp: number;
    readonly contextId?: number;
    readonly stackTrace?: RuntimeStackTrace;
}
export interface RuntimeExceptionEvent<Handle extends string> {
    readonly timestamp: number;
    readonly contextId?: number;
    readonly details: RuntimeExceptionDetails<Handle>;
}
export type RuntimeConsoleBackendEvent<Handle extends string> = {
    readonly type: 'console-api';
    readonly event: RuntimeConsoleEvent<Handle>;
} | {
    readonly type: 'exception';
    readonly event: RuntimeExceptionEvent<Handle>;
};
