import { numberOf } from "./status.js";
export const CHANGES_KIND = 'forge-changes';
export const CHANGES_ID = '@deepseek-ai/dsh-experimental-client-ui-forge/changes';
const PREFIX = 'dsh-resource://forge-changes/';
export function changesAddress(target) {
    const session = `${PREFIX}${encodeURIComponent(target.sessionId)}/`;
    return target.source.kind === 'local' ? `${session}local` : `${session}change/${encodeURIComponent(target.source.url)}`;
}
export function parseChangesAddress(address) {
    if (!address.startsWith(PREFIX))
        return undefined;
    const [session = '', kind, url, ...rest] = address.slice(PREFIX.length).split('/');
    if (session === '' || rest.length > 0)
        return undefined;
    try {
        const sessionId = decodeURIComponent(session);
        if (kind === 'local' && url === undefined)
            return { sessionId, source: { kind: 'local' } };
        if (kind === 'change' && url !== undefined && url !== '')
            return { sessionId, source: { kind: 'change', url: decodeURIComponent(url) } };
        return undefined;
    }
    catch (error) {
        void error;
        return undefined;
    }
}
export function changesTitle(source, t) {
    if (source.kind === 'local')
        return t('changes.local.title');
    const number = numberOf({ ref: null, url: source.url });
    return number === null ? t('diff.tab') : t('diff.tabNumbered', { number });
}
export function changesDefinition(t) {
    return {
        id: CHANGES_ID,
        kind: CHANGES_KIND,
        keepMounted: true,
        patterns: [`${PREFIX}**`],
        canOpen: address => parseChangesAddress(address) !== undefined,
        title: (address) => {
            const target = parseChangesAddress(address);
            return target === undefined ? address : changesTitle(target.source, t);
        },
    };
}
