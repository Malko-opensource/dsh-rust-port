export const CHANGED_FILES_PATH = '/api/changes.summary';
export const CHANGES_DIFF_PATH = '/api/changes.diff';
export const CHANGES_OPEN_PATH = '/api/changes.open';
export const CHANGED_FILES_ROUTE = CHANGED_FILES_PATH.slice(1);
export const CHANGES_DIFF_ROUTE = CHANGES_DIFF_PATH.slice(1);
export const CHANGES_OPEN_ROUTE = CHANGES_OPEN_PATH.slice(1);
export const CHANGES_REVIEW_ADDRESS = 'dsh-resource://changes-review/session/';
function isRecord(value) {
    return typeof value === 'object' && value !== null && !Array.isArray(value);
}
export function isChangedFile(value) {
    if (!isRecord(value))
        return false;
    const { path, display, added, deleted, binary, oversized } = value;
    return typeof path === 'string' && path.length > 0 && typeof display === 'string' && display.length > 0
        && Number.isSafeInteger(added) && Number.isSafeInteger(deleted)
        && (binary === undefined || binary === true) && (oversized === undefined || oversized === true);
}
export function isChangesSummary(value) {
    if (!isRecord(value))
        return false;
    const { turn, cwd, files, total, added, deleted } = value;
    return Number.isSafeInteger(turn) && turn >= 1 && typeof cwd === 'string' && Number.isSafeInteger(total)
        && Number.isSafeInteger(added) && Number.isSafeInteger(deleted)
        && Array.isArray(files) && files.every(isChangedFile);
}
function isHunk(value) {
    if (!isRecord(value))
        return false;
    const { oldStart, oldLines, newStart, newLines, lines } = value;
    return [oldStart, oldLines, newStart, newLines].every(field => Number.isSafeInteger(field) && field >= 0)
        && Array.isArray(lines) && lines.every(line => typeof line === 'string' && /^[+ -]/.test(line));
}
export function isChangesDiff(value) {
    if (!isRecord(value))
        return false;
    const { kind, path, display } = value;
    if (typeof path !== 'string' || path.length === 0 || typeof display !== 'string' || display.length === 0)
        return false;
    if (kind === 'binary' || kind === 'oversized')
        return true;
    if (kind !== 'text')
        return false;
    const { before, after, hunks, coarse } = value;
    return typeof before === 'boolean' && typeof after === 'boolean' && typeof coarse === 'boolean'
        && Array.isArray(hunks) && hunks.every(isHunk);
}
export function isChangesEvent(value) {
    return isRecord(value) && Number.isSafeInteger(value.turn) && value.turn >= 1;
}
export function changesSummaryUrl(sessionId, seq) {
    return `${CHANGED_FILES_ROUTE}?${new URLSearchParams({ sessionId, seq: String(seq) })}`;
}
export function changesDiffUrl(sessionId, seq, index) {
    return `${CHANGES_DIFF_ROUTE}?${new URLSearchParams({ sessionId, seq: String(seq), index: String(index) })}`;
}
export function changedFileUrl(sessionId, seq, index) {
    return `${CHANGES_OPEN_ROUTE}?${new URLSearchParams({ sessionId, seq: String(seq), index: String(index) })}`;
}
export function changesReviewAddress(coordinates) {
    const { sessionId, seq, turn } = coordinates;
    return `${CHANGES_REVIEW_ADDRESS}${encodeURIComponent(sessionId)}/${seq}/${turn}`;
}
export function parseChangesReviewAddress(address) {
    if (!address.startsWith(CHANGES_REVIEW_ADDRESS))
        return undefined;
    const parts = address.slice(CHANGES_REVIEW_ADDRESS.length).split('/');
    if (parts.length !== 3)
        return undefined;
    const [sessionId, seq, turn] = parts;
    if (sessionId === '' || !/^\d+$/.test(seq) || !/^[1-9]\d*$/.test(turn))
        return undefined;
    try {
        return { sessionId: decodeURIComponent(sessionId), seq: Number(seq), turn: Number(turn) };
    }
    catch {
        return undefined;
    }
}
