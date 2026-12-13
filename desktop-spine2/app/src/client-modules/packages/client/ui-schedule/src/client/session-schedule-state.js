const NO_RECORDS = [];
export function selectSessionScheduleFacts(snapshot, sessionId) {
    if (!snapshot.settled)
        return { hasActive: false, records: NO_RECORDS };
    const records = snapshot.records.filter(record => record.status === 'active' && record.target.kind !== 'new' && record.target.sessionId === sessionId);
    return { hasActive: records.length > 0, records };
}
function sameSessionScheduleFacts(left, right) {
    return left.hasActive === right.hasActive
        && left.records.length === right.records.length
        && left.records.every((record, index) => record === right.records[index]);
}
export function useSessionScheduleFacts(useCatalog, sessionId) {
    return useCatalog(snapshot => selectSessionScheduleFacts(snapshot, sessionId), sameSessionScheduleFacts);
}
