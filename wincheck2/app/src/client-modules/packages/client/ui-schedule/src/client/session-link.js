export function sessionLinkState(id, sessions, workspaces) {
    if (workspaces.state === 'error')
        return 'unavailable';
    if (sessions.phase === 'pending' || workspaces.phase === 'pending')
        return 'loading';
    if (workspaces.archivedSessionIds.includes(id))
        return 'archived';
    if (!sessions.ids.includes(id))
        return 'unavailable';
    return 'available';
}
