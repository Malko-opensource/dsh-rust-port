export function flattenLineage(summaries) {
    const byId = new Map();
    for (const s of summaries)
        byId.set(s.sessionId, s);
    const children = new Map();
    const roots = [];
    for (const s of summaries) {
        if (s.origin === 'subagent' && s.parentSessionId !== undefined && byId.has(s.parentSessionId)) {
            const list = children.get(s.parentSessionId) ?? [];
            list.push(s);
            children.set(s.parentSessionId, list);
        }
        else {
            roots.push(s);
        }
    }
    const out = [];
    const visited = new Set();
    const walk = (s, depth) => {
        if (visited.has(s.sessionId)) {
            console.warn(`[session-controller] lineage cycle at ${s.sessionId}; emitting as root`);
            return;
        }
        visited.add(s.sessionId);
        const { agentAvailable: _agentAvailable, ...row } = s;
        out.push({
            ...row,
            depth,
        });
        const kids = children.get(s.sessionId);
        if (kids === undefined)
            return;
        for (const kid of kids)
            walk(kid, depth + 1);
    };
    for (const root of roots)
        walk(root, 0);
    for (const s of summaries) {
        if (!visited.has(s.sessionId))
            walk(s, 0);
    }
    return out;
}
