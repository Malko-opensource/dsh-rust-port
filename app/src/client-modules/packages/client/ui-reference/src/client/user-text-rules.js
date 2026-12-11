export function mentionPath(mention) {
    return mention.slice(1).replace(/^"|"$/gu, '');
}
function nextPath(text, from, folder) {
    const tokens = /(?<!\S)(@"[^"\n]+"|@[^\s]+)/gu;
    tokens.lastIndex = from;
    for (let match = tokens.exec(text); match !== null; match = tokens.exec(text)) {
        const token = match[0];
        const raw = token.startsWith('@"') ? token : token.replace(/[.,;:!?，。；：！？]+$/u, '');
        if (raw.length <= 1)
            continue;
        const path = mentionPath(raw);
        if (path.endsWith('/') !== folder)
            continue;
        const label = path.split(/[\\/]/u).filter(Boolean).at(-1) ?? raw.slice(1);
        return { start: match.index, end: match.index + raw.length, data: { path, label } };
    }
    return undefined;
}
export const fileReferenceRule = {
    id: 'file',
    order: 30,
    match(text, from) {
        const candidate = nextPath(text, from, false);
        return candidate === undefined ? undefined : { id: 'file', ...candidate };
    },
};
export const folderReferenceRule = {
    id: 'folder',
    order: 30,
    match(text, from) {
        const candidate = nextPath(text, from, true);
        return candidate === undefined ? undefined : { id: 'folder', ...candidate };
    },
};
