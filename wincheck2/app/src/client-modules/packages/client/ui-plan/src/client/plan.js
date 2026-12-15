function record(value) {
    return typeof value === 'object' && value !== null && !Array.isArray(value);
}
export function submittedPlan(event) {
    if (event.type !== 'tool/call' && event.type !== 'tool/ptc-dispatch-start' && event.type !== 'tool/ptc-dispatch')
        return undefined;
    const data = event.data;
    if (!record(data) || data.name !== 'exit_plan_mode')
        return undefined;
    const callId = event.type === 'tool/call' ? data.callId : data.subCallId;
    if (typeof callId !== 'string' || callId === '')
        return undefined;
    let args = data.arguments;
    if (event.type === 'tool/call') {
        if (typeof args !== 'string')
            return undefined;
        try {
            args = JSON.parse(args);
        }
        catch (_error) {
            return undefined;
        }
    }
    if (!record(args) || typeof args.plan !== 'string')
        return undefined;
    const markdown = args.plan;
    const title = /^#\s+(\S[^\r\n]*)/.exec(markdown.trim())?.[1];
    return title === undefined ? undefined : { callId: callId, markdown, title };
}
export function planAddress(target) {
    const { session, callId } = target;
    const parts = session.kind === 'session'
        ? [session.sessionId, callId]
        : ['subagent', session.parentSessionId, session.childSessionId, session.mode, callId];
    return `dsh-resource://plan/${parts.map(encodeURIComponent).join('/')}`;
}
export function parsePlanAddress(address) {
    const match = /^dsh-resource:\/\/plan\/([^?#]+)$/.exec(address);
    if (match === null)
        return undefined;
    try {
        const parts = match[1].split('/').map(decodeURIComponent);
        if (parts.some(part => part === ''))
            return undefined;
        if (parts.length === 2)
            return {
                session: { kind: 'session', sessionId: parts[0] }, callId: parts[1],
            };
        if (parts.length === 5 && parts[0] === 'subagent' && (parts[3] === 'one-shot' || parts[3] === 'continuable' || parts[3] === 'unknown'))
            return {
                session: { kind: 'subagent', parentSessionId: parts[1], childSessionId: parts[2], mode: parts[3] },
                callId: parts[4],
            };
        return undefined;
    }
    catch (_error) {
        return undefined;
    }
}
