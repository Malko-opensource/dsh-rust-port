import type { ClientRemoteObjectHandle } from "../../../../../../../../../client-modules/packages/experimental/inspector/src/shared/bridge/ids.js";
import type { RuntimeExceptionDetails, RuntimeInternalPropertyDescriptor, RuntimeCallArgument, RuntimeAwaitPromiseRequest, RuntimeCallFunctionRequest, RuntimeCompletion, RuntimeEvaluateRequest, RuntimeGetPropertiesRequest, RuntimePropertyDescriptor, RuntimeRemoteObject } from "../../../cdp/index.js";
export type ClientRuntimeRemoteObject = RuntimeRemoteObject<ClientRemoteObjectHandle>;
export type ClientRuntimePropertyDescriptor = RuntimePropertyDescriptor<ClientRemoteObjectHandle>;
export type ClientRuntimeInternalPropertyDescriptor = RuntimeInternalPropertyDescriptor<ClientRemoteObjectHandle>;
export type ClientRuntimeExceptionDetails = RuntimeExceptionDetails<ClientRemoteObjectHandle>;
export type ClientCallArgument = RuntimeCallArgument<ClientRemoteObjectHandle>;
export interface ClientRuntimeEvaluateCommand extends RuntimeEvaluateRequest {
    readonly op: 'evaluate';
}
export interface ClientRuntimeGetPropertiesCommand extends RuntimeGetPropertiesRequest<ClientRemoteObjectHandle> {
    readonly op: 'get-properties';
}
export interface ClientRuntimeCallFunctionCommand extends RuntimeCallFunctionRequest<ClientRemoteObjectHandle> {
    readonly op: 'call-function';
}
export interface ClientRuntimeAwaitPromiseCommand extends RuntimeAwaitPromiseRequest<ClientRemoteObjectHandle> {
    readonly op: 'await-promise';
}
export interface ClientRuntimeReleaseObjectCommand {
    readonly op: 'release-object';
    readonly handle: ClientRemoteObjectHandle;
}
export interface ClientRuntimeReleaseObjectGroupCommand {
    readonly op: 'release-object-group';
    readonly objectGroup: string;
}
export interface ClientRuntimeGlobalLexicalScopeNamesCommand {
    readonly op: 'global-lexical-scope-names';
}
export type ClientRuntimeCommand = ClientRuntimeEvaluateCommand | ClientRuntimeGetPropertiesCommand | ClientRuntimeCallFunctionCommand | ClientRuntimeAwaitPromiseCommand | ClientRuntimeReleaseObjectCommand | ClientRuntimeReleaseObjectGroupCommand | ClientRuntimeGlobalLexicalScopeNamesCommand;
export type ClientRuntimeCompletion = RuntimeCompletion<ClientRemoteObjectHandle>;
export type ClientRuntimeResult = {
    readonly op: 'evaluate';
    readonly completion: ClientRuntimeCompletion;
} | {
    readonly op: 'get-properties';
    readonly properties: readonly ClientRuntimePropertyDescriptor[];
    readonly internalProperties?: readonly ClientRuntimeInternalPropertyDescriptor[];
    readonly exceptionDetails?: ClientRuntimeExceptionDetails;
} | {
    readonly op: 'call-function';
    readonly completion: ClientRuntimeCompletion;
} | {
    readonly op: 'await-promise';
    readonly completion: ClientRuntimeCompletion;
} | {
    readonly op: 'release-object';
} | {
    readonly op: 'release-object-group';
} | {
    readonly op: 'global-lexical-scope-names';
    readonly names: readonly string[];
};
export interface ClientRuntimeError {
    readonly code: 'invalid-request' | 'object-not-found' | 'unsupported' | 'timeout' | 'result-too-large' | 'internal-error';
    readonly message: string;
}
