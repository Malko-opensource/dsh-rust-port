import { HarnessError } from "../../../util/error/src/index.js";
class RemoteError extends HarnessError {
    code;
    details;
    isDSHRemoteError = true;
    constructor(code, message, details, options) {
        super(message, code, options);
        this.code = code;
        this.details = details;
        this.name = 'RemoteError';
    }
}
function remoteErrorOf(value) {
    if (typeof value === 'object' && value !== null
        && value.isDSHRemoteError === true
        && typeof value.code === 'string') {
        return value;
    }
    return undefined;
}
export { RemoteError, remoteErrorOf };
