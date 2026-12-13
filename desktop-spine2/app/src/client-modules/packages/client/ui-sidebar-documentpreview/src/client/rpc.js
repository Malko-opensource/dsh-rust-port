import { parseFileAddress } from "../../../../../../ported/packages/util/workspace-path/src/index.ts";
export function hostFileOf(address) {
    const parsed = parseFileAddress(address);
    if (parsed?.scope !== 'session')
        throw new Error(`ui-sidebar-documentpreview: not a session file address "${address}"`);
    return { sessionId: parsed.sessionId, path: parsed.path };
}
export function createReadPage(remote) {
    return (sessionId, path, offset, signal) => remote.workspaceFiles.read(sessionId, path, { offset }, signal);
}
