import { remoteErrorOf, RemoteError } from "./ported/packages/typert/protocol/src/remote-error.js";
function carrierFailure(endpoint, error) {
    return internalFailure(`client api: ${endpoint} failed: ${error instanceof Error ? error.message : String(error)}`);
}
function cancelledFailure(endpoint, cause) {
    return {
        ok: false,
        error: new RemoteError('gateway/cancelled', `client api: Remote invocation "${endpoint}" was aborted`, {}, { cause }),
    };
}
function internalFailure(message) {
    return { ok: false, error: new RemoteError('gateway/internal', message, {}) };
}
function isRemoteFailure(error) {
    return remoteErrorOf(error) !== undefined;
}
export { isRemoteFailure, carrierFailure, cancelledFailure };
