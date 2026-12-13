import { languageForPath } from "./code-language.js";
import { highlightLines } from "./highlight.js";
export const DIFF_FENCE_LANGUAGES = new Set(['diff', 'patch']);
export function isDiffFenceLanguage(lang) {
    return lang !== undefined && DIFF_FENCE_LANGUAGES.has(lang.toLowerCase());
}
const DIFF_META_PREFIXES = [
    'diff --git ', 'index ', 'old mode ', 'new mode ', 'new file mode ', 'deleted file mode ',
    'similarity index ', 'dissimilarity index ', 'rename from ', 'rename to ', 'copy from ', 'copy to ',
    'Binary files ', 'GIT binary patch', '\\ No newline',
];
const HUNK_HEADER = /^@@ -(\d+)(?:,(\d+))? \+(\d+)(?:,(\d+))? @@/u;
function hunkRemainder(raw) {
    const match = HUNK_HEADER.exec(raw);
    if (match === null)
        return undefined;
    return {
        old: match[2] === undefined ? 1 : Number(match[2]),
        new: match[4] === undefined ? 1 : Number(match[4]),
    };
}
function isDiffMeta(raw) {
    return DIFF_META_PREFIXES.some(prefix => raw.startsWith(prefix));
}
function headerLanguage(raw) {
    const path = raw.slice(4).replace(/\t.*$/u, '').trim();
    const unquoted = path.startsWith('"') && path.endsWith('"')
        ? path.slice(1, -1).replace(/\\(["\\])/gu, '$1')
        : path;
    if (unquoted === '' || unquoted === '/dev/null')
        return undefined;
    return languageForPath(unquoted.replace(/^[ab]\//u, ''));
}
export function parseDiffFence(code) {
    const rows = [];
    const languages = new Map();
    let inHunk = false;
    let remainder;
    let file = -1;
    const push = (row) => {
        rows.push({ ...row, file });
    };
    for (const raw of code.split('\n')) {
        if (raw.startsWith('diff --git ')) {
            inHunk = false;
            remainder = undefined;
            push({ kind: 'meta', marker: '', body: '', raw });
            continue;
        }
        if (raw.startsWith('@@')) {
            inHunk = true;
            remainder = hunkRemainder(raw);
            push({ kind: 'hunk', marker: '', body: '', raw });
            continue;
        }
        if (!inHunk && (raw.startsWith('--- ') || raw.startsWith('+++ '))) {
            if (raw.startsWith('--- '))
                file += 1;
            const language = headerLanguage(raw);
            if (language !== undefined)
                languages.set(file, language);
            push({ kind: 'meta', marker: '', body: '', raw });
            continue;
        }
        if (isDiffMeta(raw)) {
            push({ kind: 'meta', marker: '', body: '', raw });
            continue;
        }
        if (raw.startsWith('+')) {
            if (remainder !== undefined)
                remainder.new -= 1;
            push({ kind: 'add', marker: '+', body: raw.slice(1), raw });
        }
        else if (raw.startsWith('-')) {
            if (remainder !== undefined)
                remainder.old -= 1;
            push({ kind: 'del', marker: '-', body: raw.slice(1), raw });
        }
        else if (raw.startsWith(' ')) {
            if (remainder !== undefined) {
                remainder.old -= 1;
                remainder.new -= 1;
            }
            push({ kind: 'context', marker: ' ', body: raw.slice(1), raw });
        }
        else {
            push({ kind: 'context', marker: '', body: raw, raw });
        }
        if (inHunk && remainder !== undefined && remainder.old <= 0 && remainder.new <= 0)
            inHunk = false;
    }
    return { rows, languages };
}
export function isDiffContent(row) {
    return row.kind === 'add' || row.kind === 'del' || row.kind === 'context';
}
export function diffFenceTokens(diff) {
    const groups = new Map();
    for (const [index, row] of diff.rows.entries()) {
        if (!isDiffContent(row))
            continue;
        const sides = row.kind === 'del'
            ? ['old']
            : row.kind === 'add' ? ['new'] : ['old', 'new'];
        for (const side of sides) {
            const key = `${row.file}:${side}`;
            const entry = { row: index, body: row.body, kind: row.kind };
            const list = groups.get(key);
            if (list === undefined)
                groups.set(key, [entry]);
            else
                list.push(entry);
        }
    }
    if (groups.size === 0)
        return undefined;
    const tokens = new Map();
    let highlighted = false;
    for (const [key, entries] of groups) {
        const separator = key.lastIndexOf(':');
        const language = diff.languages.get(Number(key.slice(0, separator)));
        const side = key.slice(separator + 1);
        const lines = highlightLines(entries.map(entry => entry.body).join('\n'), language);
        if (lines === undefined)
            continue;
        highlighted = true;
        entries.forEach((entry, lineIndex) => {
            const line = lines[lineIndex] ?? [];
            if (side === 'old' || entry.kind === 'add')
                tokens.set(entry.row, line);
        });
    }
    return highlighted ? tokens : undefined;
}
