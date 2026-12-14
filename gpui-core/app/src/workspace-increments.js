function acceptIncrement(accept, frame) {
    switch (frame.type) {
        case 'replace':
            accept.replaceBaseline(frame.value);
            return;
        case 'upsert':
            accept.upsertView(frame.workspace);
            return;
        case 'remove':
            accept.removeView(frame.workspaceId);
            return;
        case 'order':
            accept.replaceOrder(frame.workspaceIds);
            return;
        case 'archived':
            accept.replaceArchived(frame.archivedSessionIds);
            return;
        case 'pinned':
            accept.replacePinned(frame.pinnedSessionIds);
            return;
        default:
            return assertNever(frame);
    }
}
function assertNever(value) {
    throw new Error(`unreachable Workspace increment: ${JSON.stringify(value)}`);
}
export { acceptIncrement };
