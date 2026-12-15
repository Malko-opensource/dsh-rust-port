export function createSearch(remote) {
    return (sessionId, request, signal) => remote.workspaceFiles.search(sessionId, request, signal);
}
