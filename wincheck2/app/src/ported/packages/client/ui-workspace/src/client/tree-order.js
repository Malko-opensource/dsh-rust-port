import { assertNever } from "../../../../util/values/src/weak-map-with-values.js";
const UNGROUPED_KEY = '';
function owningGroupKey(workspaces, sessionId) {
    return workspaces.find(workspace => workspace.sessionIds.includes(sessionId))
        ?.workspaceId ?? UNGROUPED_KEY;
}
function currentRowSessionId(list) {
    let session = Object.values(list.byId).find(row => (row.retainedBy.mainView ?? 0) > 0);
    const seen = new Set();
    while ((session?.origin === 'subagent' || session?.origin === 'side') && session.parentId !== undefined && !seen.has(session.id)) {
        seen.add(session.id);
        const parent = list.byId[session.parentId];
        if (parent === undefined)
            break;
        session = parent;
    }
    return session?.id;
}
function orderByRecency(sessionIds, summaries) {
    return sessionIds.flatMap((id) => {
        const summary = summaries[id];
        if (summary === undefined)
            return [];
        return [{ id, rank: summary.updatedAt }];
    })
        .sort((a, b) => {
        if (a.rank !== b.rank)
            return b.rank - a.rank;
        return a.id < b.id ? -1 : 1;
    })
        .map(member => member.id);
}
function reconcileManualOrder(memberIds, savedOrder, summaries, rowState) {
    const members = new Map(memberIds.map(id => [id, id]));
    const included = new Set();
    const ordered = [];
    for (const key of savedOrder ?? []) {
        const id = members.get(key);
        if (id === undefined || included.has(key))
            continue;
        ordered.push(id);
        included.add(key);
    }
    const archived = new Set(rowState?.archivedSessionIds);
    const pins = [];
    for (const sessionId of rowState?.pinnedSessionIds ?? []) {
        const id = members.get(sessionId);
        if (id === undefined || included.has(id) || archived.has(id) || summaries[id] === undefined)
            continue;
        pins.push(id);
        included.add(id);
    }
    const ordinary = [];
    const archives = [];
    for (const id of orderByRecency([...members.values()].filter(id => !included.has(id)), summaries)) {
        if (archived.has(id))
            archives.push(id);
        else
            ordinary.push(id);
    }
    return [...pins, ...ordered, ...ordinary, ...archives];
}
function pinCurrentBlank(order, currentBlank) {
    if (currentBlank === undefined)
        return [...order];
    return [currentBlank, ...order.filter(id => id !== currentBlank)];
}
function sessionVisible(session, current, archived, archivedFilter) {
    if (session.origin === 'subagent' || session.origin === 'side')
        return false;
    if (session.blank && session.id !== current)
        return false;
    switch (archivedFilter) {
        case 'default':
            return !archived.has(session.id);
        case 'show':
            return true;
        case 'only':
            return archived.has(session.id);
        default:
            return assertNever(archivedFilter);
    }
}
function sectionMembers(members, pinned, archived) {
    const placeholders = [];
    const leading = [];
    const rest = [];
    for (const member of members) {
        if (member.blank)
            placeholders.push(member);
        else if (!archived.has(member.id) && pinned.has(member.id))
            leading.push(member);
        else
            rest.push(member);
    }
    return [...placeholders, ...leading, ...rest];
}
function sessionTitle(session) {
    return session.blank ? '' : (session.title?.trim() ?? '');
}
function sessionMemberIds(list) {
    return visibleSessionIds(list, [], 'show');
}
function visibleSessionIds(list, archivedSessionIds, archivedFilter) {
    const archived = new Set(archivedSessionIds);
    const current = currentRowSessionId(list);
    return list.ids.filter((id) => {
        const s = list.byId[id];
        return s !== undefined && sessionVisible(s, current, archived, archivedFilter);
    });
}
export { UNGROUPED_KEY, owningGroupKey, orderByRecency, reconcileManualOrder, pinCurrentBlank, currentRowSessionId, sessionVisible, sectionMembers, sessionTitle, sessionMemberIds, visibleSessionIds };
