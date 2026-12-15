export function draftTarget(draft, original) {
    if (draft.target === 'session')
        return { kind: 'session', sessionId: draft.sessionId };
    const previous = original?.target.kind === 'session' ? undefined : original?.target.create;
    const create = {
        ...(draft.cwd === '' ? {} : { cwd: draft.cwd }),
        ...((previous?.cwd ?? '') === draft.cwd && previous?.agentPreset !== undefined ? { agentPreset: previous.agentPreset } : {}),
    };
    return { kind: draft.target, create };
}
