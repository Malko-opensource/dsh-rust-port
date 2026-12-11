export const PRESENT_OPEN_PATH = '/api/present.open';
export const PRESENT_HOST_PATH = '/api/present.host';
export const PRESENT_OPEN_ROUTE = PRESENT_OPEN_PATH.slice(1);
export const PRESENT_HOST_ROUTE = PRESENT_HOST_PATH.slice(1);
export function isPresentedHost(value) {
    if (typeof value !== 'object' || value === null)
        return false;
    const host = value;
    return typeof host.name === 'string' && typeof host.available === 'boolean'
        && (host.fileManager === null || host.fileManager === 'finder'
            || host.fileManager === 'explorer' || host.fileManager === 'directory');
}
export function isPresentedFile(value) {
    if (typeof value !== 'object' || value === null || Array.isArray(value))
        return false;
    const { path, description } = value;
    return typeof path === 'string' && path.trim().length > 0
        && (description === undefined || typeof description === 'string');
}
export function presentedFileUrl(sessionId, seq, index) {
    return `${PRESENT_OPEN_ROUTE}?${new URLSearchParams({ sessionId, seq: String(seq), index: String(index) })}`;
}
export function isPresentedData(value) {
    if (typeof value !== 'object' || value === null || Array.isArray(value))
        return false;
    const { turn, callId, files } = value;
    return typeof turn === 'number' && Number.isSafeInteger(turn) && turn >= 1
        && typeof callId === 'string' && callId.length > 0 && Array.isArray(files);
}
export function basename(path) {
    const at = Math.max(path.lastIndexOf('/'), path.lastIndexOf('\\'));
    return at === -1 ? path : path.slice(at + 1);
}
