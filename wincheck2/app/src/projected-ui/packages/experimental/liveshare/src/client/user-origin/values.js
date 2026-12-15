export function shareViewerAuthor(source) {
    if (typeof source !== 'object' || source === null)
        return undefined;
    const input = source;
    if (input.kind !== 'user')
        return undefined;
    if (typeof input.principal !== 'object' || input.principal === null)
        return undefined;
    const principal = input.principal;
    if (principal.kind !== 'share-viewer')
        return undefined;
    if (typeof principal.shareId !== 'string' || principal.shareId.trim() === '')
        return undefined;
    if (typeof principal.actor !== 'object' || principal.actor === null)
        return undefined;
    const actor = principal.actor;
    const subjectId = actor.subjectId;
    if (typeof subjectId !== 'string' || subjectId.trim() === '')
        return undefined;
    const displayName = actor.displayName;
    return {
        subjectId,
        ...(typeof displayName === 'string' && displayName.trim() !== '' ? { displayName } : {}),
    };
}

export function shareViewerSubject(source) {
    return shareViewerAuthor(source)?.subjectId;
}
