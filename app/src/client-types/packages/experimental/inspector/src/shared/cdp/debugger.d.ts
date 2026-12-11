import type { InspectorJsonValue } from "../../../../../../../client-modules/packages/experimental/inspector/src/shared/json.js";
import type { RuntimeScriptKey } from "./ids.js";
import type { RuntimeStackTrace } from "./errors.js";
import type { RuntimeCompletion } from "./operations.js";
import type { RuntimeRemoteObject } from "./remote-object.js";
export interface RuntimeDebuggerLocation {
    readonly scriptKey: RuntimeScriptKey;
    readonly lineNumber: number;
    readonly columnNumber?: number;
}
export interface RuntimeDebuggerScope<Handle extends string> {
    readonly type: string;
    readonly object: RuntimeRemoteObject<Handle>;
    readonly name?: string;
    readonly startLocation?: RuntimeDebuggerLocation;
    readonly endLocation?: RuntimeDebuggerLocation;
}
export interface RuntimeDebuggerCallFrame<Handle extends string> {
    readonly callFrameId: string;
    readonly functionName: string;
    readonly functionLocation?: RuntimeDebuggerLocation;
    readonly location: RuntimeDebuggerLocation;
    readonly url: string;
    readonly scopeChain: readonly RuntimeDebuggerScope<Handle>[];
    readonly thisObject: RuntimeRemoteObject<Handle>;
    readonly returnValue?: RuntimeRemoteObject<Handle>;
}
export interface RuntimeCallFrameEvaluationRequest {
    readonly callFrameId: string;
    readonly expression: string;
    readonly objectGroup?: string;
    readonly includeCommandLineAPI?: boolean;
    readonly silent?: boolean;
    readonly returnByValue?: boolean;
    readonly generatePreview?: boolean;
    readonly throwOnSideEffect?: boolean;
    readonly timeoutMs?: number;
}
export interface RuntimeDebuggerEnableRequest {
    readonly maxScriptsCacheSize?: number;
}
export interface RuntimeDebuggerResumeRequest {
    readonly terminateOnResume?: boolean;
}
export type RuntimeDebuggerEvent<Handle extends string> = {
    readonly type: 'paused';
    readonly callFrames: readonly RuntimeDebuggerCallFrame<Handle>[];
    readonly reason: string;
    readonly data?: InspectorJsonValue;
    readonly hitBreakpoints?: readonly string[];
    readonly asyncStackTrace?: RuntimeStackTrace;
} | {
    readonly type: 'resumed';
} | {
    readonly type: 'breakpoint-resolved';
    readonly breakpointId: string;
    readonly location: RuntimeDebuggerLocation;
};
export type RuntimeCallFrameEvaluation<Handle extends string> = RuntimeCompletion<Handle>;
