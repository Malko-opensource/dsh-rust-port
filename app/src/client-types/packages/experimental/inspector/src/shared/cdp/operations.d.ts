import type { InspectorJsonObject, InspectorJsonValue } from "../../../../../../../client-modules/packages/experimental/inspector/src/shared/json.js";
import type { RuntimeExceptionDetails } from "./errors.js";
import type { RuntimeInternalPropertyDescriptor, RuntimePrivatePropertyDescriptor, RuntimePropertyDescriptor } from "./property.js";
import type { RuntimeRemoteObject } from "./remote-object.js";
export type RuntimeCallArgument<Handle extends string> = {
    readonly kind: 'value';
    readonly value: InspectorJsonValue;
} | {
    readonly kind: 'unserializable';
    readonly value: string;
} | {
    readonly kind: 'object';
    readonly handle: Handle;
} | {
    readonly kind: 'undefined';
};
export type RuntimeExecutionContext = {
    readonly kind: 'numeric';
    readonly id: number;
} | {
    readonly kind: 'unique';
    readonly id: string;
};
export interface RuntimeEvaluateRequest {
    readonly expression: string;
    readonly context?: RuntimeExecutionContext;
    readonly objectGroup?: string;
    readonly includeCommandLineAPI?: boolean;
    readonly silent?: boolean;
    readonly returnByValue?: boolean;
    readonly generatePreview?: boolean;
    readonly userGesture?: boolean;
    readonly awaitPromise?: boolean;
    readonly disableBreaks?: boolean;
    readonly replMode?: boolean;
    readonly allowUnsafeEvalBlockedByCSP?: boolean;
    readonly throwOnSideEffect?: boolean;
    readonly serializationOptions?: InspectorJsonObject;
    readonly timeoutMs?: number;
}
export interface RuntimeGetPropertiesRequest<Handle extends string> {
    readonly handle: Handle;
    readonly ownProperties?: boolean;
    readonly accessorPropertiesOnly?: boolean;
    readonly generatePreview?: boolean;
    readonly nonIndexedPropertiesOnly?: boolean;
}
export interface RuntimeCallFunctionRequest<Handle extends string> {
    readonly functionDeclaration: string;
    readonly context?: RuntimeExecutionContext;
    readonly receiver?: Handle;
    readonly arguments?: readonly RuntimeCallArgument<Handle>[];
    readonly objectGroup?: string;
    readonly silent?: boolean;
    readonly returnByValue?: boolean;
    readonly generatePreview?: boolean;
    readonly userGesture?: boolean;
    readonly awaitPromise?: boolean;
    readonly throwOnSideEffect?: boolean;
    readonly serializationOptions?: InspectorJsonObject;
}
export interface RuntimeAwaitPromiseRequest<Handle extends string> {
    readonly promise: Handle;
    readonly returnByValue?: boolean;
    readonly generatePreview?: boolean;
}
export interface RuntimeCompletion<Handle extends string> {
    readonly result: RuntimeRemoteObject<Handle>;
    readonly exceptionDetails?: RuntimeExceptionDetails<Handle>;
}
export interface RuntimeProperties<Handle extends string> {
    readonly properties: readonly RuntimePropertyDescriptor<Handle>[];
    readonly internalProperties?: readonly RuntimeInternalPropertyDescriptor<Handle>[];
    readonly privateProperties?: readonly RuntimePrivatePropertyDescriptor<Handle>[];
    readonly exceptionDetails?: RuntimeExceptionDetails<Handle>;
}
