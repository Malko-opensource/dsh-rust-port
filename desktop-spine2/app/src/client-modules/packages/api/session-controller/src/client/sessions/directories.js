function projectedString(values, key) {
    if (values === undefined)
        return undefined;
    const value = Reflect.get(values, key);
    return typeof value === 'string' ? value : undefined;
}
export function selectSessionDirectory(state, sessionId) {
    return projectedString(state.projectionsBySession[sessionId]?.values, 'workingDirectory')
        ?? projectedString(state.byId[sessionId]?.projectionValues, 'workingDirectory')
        ?? state.byId[sessionId]?.cwd;
}
export function sessionDirectory(sessions, sessionId) {
    const live = sessions.binding(sessionId)?.session.projections.faceOf('workingDirectory').getSnapshot();
    return (typeof live === 'string' ? live : undefined) ?? selectSessionDirectory(sessions.list.getSnapshot(), sessionId);
}
