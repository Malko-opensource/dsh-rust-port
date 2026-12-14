import { sessionFileAddress } from "../../../../../../../ported/packages/util/workspace-path/src/index.ts";
import { hostFileOf } from "../rpc.js";
export function createReadHtmlRelative(readRelated, address, lifetime, addResource) {
    return async (reference, signal) => {
        const suffix = reference.search(/[?#]/u);
        const path = decodeURIComponent(suffix === -1 ? reference : reference.slice(0, suffix));
        if (path.length === 0 || /^(?:[a-z][a-z\d+.-]*:|[/\\])/iu.test(path) || path.includes('\0') || path.includes('\\')) {
            throw new Error('HTML dependency must use a relative file path');
        }
        const combined = AbortSignal.any([lifetime, signal]);
        combined.throwIfAborted();
        const file = hostFileOf(address);
        const result = await readRelated(address, path, combined);
        combined.throwIfAborted();
        if (!result.ok) {
            if ('path' in result.error.details && typeof result.error.details.path === 'string') {
                addResource(sessionFileAddress(file.sessionId, result.error.details.path));
            }
            throw new Error(result.error.message);
        }
        addResource(sessionFileAddress(file.sessionId, result.value.absolutePath));
        return result.value;
    };
}
