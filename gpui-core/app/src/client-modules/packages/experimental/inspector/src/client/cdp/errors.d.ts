import type { ClientRuntimeError } from "../../../../../../../client-types/packages/experimental/inspector/src/shared/bridge/messages/runtime/index.js";
export declare class ClientRuntimeExecutionError extends Error {
    readonly code: ClientRuntimeError['code'];
    constructor(code: ClientRuntimeError['code'], message: string);
}
