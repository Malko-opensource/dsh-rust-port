import type { RuntimeScriptKey } from "./ids.js";
import type { RuntimeRemoteObject } from "./remote-object.js";
export interface RuntimeCallFrame {
    readonly functionName: string;
    readonly scriptKey?: RuntimeScriptKey;
    readonly url: string;
    readonly lineNumber: number;
    readonly columnNumber: number;
}
export interface RuntimeStackTrace {
    readonly description?: string;
    readonly callFrames: readonly RuntimeCallFrame[];
    readonly parent?: RuntimeStackTrace;
}
export interface RuntimeExceptionDetails<Handle extends string> {
    readonly text: string;
    readonly lineNumber: number;
    readonly columnNumber: number;
    readonly url?: string;
    readonly stackTrace?: RuntimeStackTrace;
    readonly exception?: RuntimeRemoteObject<Handle>;
}
