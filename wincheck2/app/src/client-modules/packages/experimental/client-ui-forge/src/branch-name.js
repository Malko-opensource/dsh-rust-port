export const LOCAL_REF_PREFIX = 'refs/heads/';
export const REMOTE_REF_PREFIX = 'refs/remotes/';
const FORBIDDEN = /[\u0000-\u001f\u007f~^:?*[\\]/;
export function branchNameProblem(name) {
    if (name.length === 0)
        return 'empty';
    if (/\s/.test(name))
        return 'space';
    if (FORBIDDEN.test(name))
        return 'character';
    if (name.startsWith('-'))
        return 'leading-dash';
    if (name.startsWith('/'))
        return 'leading-slash';
    if (name.endsWith('/'))
        return 'trailing-slash';
    if (name.includes('//'))
        return 'double-slash';
    if (name.includes('..'))
        return 'double-dot';
    if (name.endsWith('.'))
        return 'trailing-dot';
    if (name === '@')
        return 'at';
    if (name.includes('@{'))
        return 'at-brace';
    const segments = name.split('/');
    if (segments.some(segment => segment.startsWith('.')))
        return 'dot-segment';
    if (segments.some(segment => segment.endsWith('.lock')))
        return 'lock-segment';
    return null;
}
export function branchLabel(ref) {
    for (const prefix of [LOCAL_REF_PREFIX, REMOTE_REF_PREFIX]) {
        if (ref.startsWith(prefix) && ref.length > prefix.length)
            return ref.slice(prefix.length);
    }
    return ref;
}
export function isRemoteRef(ref) {
    return ref !== null && ref.startsWith(REMOTE_REF_PREFIX) && ref.length > REMOTE_REF_PREFIX.length;
}
