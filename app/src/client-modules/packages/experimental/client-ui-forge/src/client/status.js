export const TONE_LABEL = {
    open: 'change.state.open',
    blocked: 'change.state.blocked',
    draft: 'change.state.draft',
    merged: 'change.state.merged',
    closed: 'change.state.closed',
    unknown: 'change.state.unknown',
};
const SETTLED = {
    none: 'none',
    pending: 'running',
    success: 'passed',
};
export function toneOf(snapshot) {
    if (snapshot === null)
        return 'unknown';
    if (snapshot.state !== 'open')
        return snapshot.state;
    if (snapshot.draft)
        return 'draft';
    if (snapshot.checksRollup === 'failure' || snapshot.reviewDecision === 'changes-requested' || snapshot.mergeability === 'conflicting') {
        return 'blocked';
    }
    return 'open';
}
export function checkCounts(checks) {
    let failed = 0;
    let running = 0;
    let passed = 0;
    let cancelled = 0;
    for (const check of checks) {
        if (check.state === 'failure')
            failed++;
        else if (check.state === 'pending')
            running++;
        else if (check.state === 'success')
            passed++;
        else if (check.state === 'cancelled')
            cancelled++;
    }
    return { failed, running, passed, cancelled, other: checks.length - failed - running - passed - cancelled };
}
export function ciSummary(snapshot) {
    if (snapshot.checksRollup === 'failure') {
        if (snapshot.checksTruncated)
            return { kind: 'failed', count: 0 };
        const counts = checkCounts(snapshot.checks);
        return counts.failed === 0 && counts.cancelled > 0
            ? { kind: 'cancelled', count: counts.cancelled }
            : { kind: 'failed', count: counts.failed };
    }
    return { kind: SETTLED[snapshot.checksRollup] };
}
export function flagOf(snapshot) {
    if (snapshot.state !== 'open')
        return undefined;
    if (snapshot.reviewDecision === 'changes-requested')
        return 'changesRequested';
    if (snapshot.mergeability === 'conflicting')
        return 'conflicting';
    return snapshot.draft ? 'draft' : undefined;
}
export function needsAttention(entry) {
    return toneOf(entry.snapshot) === 'blocked';
}
export function defaultExpanded(entries) {
    return new Set(entries.length === 1 ? entries.map(entry => entry.url) : []);
}
export function openChangeRequestOf(state) {
    const branch = state.checkout.state === 'ready' ? state.checkout.checkout.branch : null;
    if (branch === null)
        return undefined;
    return state.changeRequests.find(entry => entry.snapshot?.state === 'open' && entry.snapshot.headBranch === branch);
}
export function numberOf(entry) {
    if (entry.ref !== null)
        return entry.ref.number;
    const [, digits = ''] = /\/(\d+)\/?(?:[?#].*)?$/s.exec(entry.url) ?? [];
    const number = Number(digits);
    return digits.length > 0 && Number.isSafeInteger(number) ? number : null;
}
export function checkDuration(check) {
    if (check.startedAt === null || check.completedAt === null)
        return undefined;
    const elapsed = Date.parse(check.completedAt) - Date.parse(check.startedAt);
    return Number.isFinite(elapsed) && elapsed >= 0 ? elapsed : undefined;
}
const BLOCKERS = [
    { key: 'change.blocked.conflict', applies: snapshot => snapshot.mergeability === 'conflicting' },
    { key: 'change.blocked.changesRequested', applies: snapshot => snapshot.reviewDecision === 'changes-requested' },
    { key: 'change.blocked.reviewRequired', applies: snapshot => snapshot.reviewDecision === 'review-required' },
    { key: 'change.blocked.checksFailed', applies: snapshot => snapshot.checksRollup === 'failure' },
    { key: 'change.blocked.checksPending', applies: snapshot => snapshot.checksRollup === 'pending' },
];
export function mergeBlockers(snapshot) {
    const found = BLOCKERS.filter(blocker => blocker.applies(snapshot)).map(blocker => blocker.key);
    return found.length > 0 ? found : ['change.blocked.other'];
}
