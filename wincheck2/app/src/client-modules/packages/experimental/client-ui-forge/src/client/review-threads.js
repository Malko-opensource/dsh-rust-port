import { assertNever } from "../../../../util/values/src/index.js";
import { hunkRows } from "./diff-rows.js";
export const THREAD_FILTERS = ['unresolved', 'resolved', 'all'];
export function placeThread(thread, view) {
    if (thread.subject === 'file')
        return { kind: 'file' };
    if (view.commits === null)
        return thread.current === null ? { kind: 'outdated' } : onLines(thread.side, thread.current);
    if (thread.side === 'R' && thread.current !== null && view.end === view.head)
        return onLines('R', thread.current);
    if (thread.side === 'R' && thread.original !== null && thread.original.commit === view.end)
        return onLines('R', thread.original);
    return thread.current === null ? { kind: 'outdated' } : { kind: 'elsewhere' };
}
function onLines(side, anchor) {
    return { kind: 'line', side, startLine: anchor.startLine, endLine: anchor.endLine };
}
export function anchorRange(side, anchor) {
    return `${side}${anchor.startLine}${anchor.endLine === anchor.startLine ? '' : `–${anchor.endLine}`}`;
}
function spotOf(file, side, line) {
    for (const [index, hunk] of file.hunks.entries()) {
        const start = side === 'L' ? hunk.oldStart : hunk.newStart;
        const count = side === 'L' ? hunk.oldLines : hunk.newLines;
        if (line < start)
            return { kind: 'gap', index };
        if (line < start + count)
            return { kind: 'hunk', index, hunk };
    }
    return { kind: 'gap', index: file.hunks.length };
}
export function inFileOrder(items, file) {
    const rank = ({ place }) => {
        switch (place.kind) {
            case 'file': return [0, 0, 0];
            case 'line': return [1, ...rowOf(file, place.side, place.endLine)];
            case 'outdated': return [2, 0, 0];
            case 'elsewhere': return [3, 0, 0];
            default: return assertNever(place, 'ThreadPlace');
        }
    };
    const keyed = items.map(item => [rank(item), item]);
    return keyed.toSorted(([a], [b]) => a[0] - b[0] || a[1] - b[1] || a[2] - b[2]).map(([, item]) => item);
}
function rowOf(file, side, line) {
    if (file === undefined)
        return [0, line];
    const spot = spotOf(file, side, line);
    if (spot.kind === 'gap')
        return [2 * spot.index, line];
    return [2 * spot.index + 1, hunkRows(spot.hunk).findIndex(row => (side === 'L' ? row.old : row.new) === line)];
}
export function passesFilter(thread, filter) {
    switch (filter) {
        case 'unresolved': return !thread.resolved;
        case 'resolved': return thread.resolved;
        case 'all': return true;
        default: return assertNever(filter, 'ThreadFilter');
    }
}
const EXCERPT_CONTEXT = 3;
export function hunkExcerpt(hunk, side, lines) {
    const header = hunk.startsWith('@@') ? hunk.split('\n', 1).join('') : null;
    const body = (header === null ? hunk : hunk.slice(header.length + 1)).split('\n');
    const other = side === 'L' ? '+' : '-';
    const kept = [];
    let wanted = lines + EXCERPT_CONTEXT;
    for (const line of body.toReversed()) {
        if (wanted === 0)
            break;
        kept.push(line);
        if (!line.startsWith(other))
            wanted -= 1;
    }
    return { header, lines: kept.reverse() };
}
export function threadQuoteSummary(thread, range) {
    const name = thread.path.slice(thread.path.lastIndexOf('/') + 1);
    return { label: range === null ? name : `${name} ${range}`, title: thread.path, detail: range ?? thread.path, body: thread.comments[0]?.body ?? '' };
}
export function formatThreadQuote(thread, url, index) {
    const anchor = thread.current ?? thread.original;
    const lines = anchor === null ? '' : anchor.startLine === anchor.endLine ? `${anchor.startLine}` : `${anchor.startLine}-${anchor.endLine}`;
    const where = thread.subject === 'file' || anchor === null ? 'Lines: whole file'
        : thread.side === 'R' ? `Side: R\nLines: ${lines}\nCommit: ${anchor.commit}`
            : `Side: L (old side: the lines number the file before the pull request's changes)\nLines: ${lines}\nDiff head: ${anchor.commit}`;
    const state = [thread.resolved ? 'resolved' : 'unresolved', ...thread.subject === 'line' && thread.current === null ? ['outdated'] : []].join(', ');
    const fence = thread.diffHunk === null ? '' : '`'.repeat(Math.max(3, ...Array.from(thread.diffHunk.matchAll(/`+/g), match => match[0].length + 1)));
    const hunk = thread.diffHunk === null ? '' : `Diff hunk:\n${fence}diff\n${thread.diffHunk}\n${fence}\n`;
    const comments = thread.comments.map(comment => `${comment.author === null ? 'Unknown author' : `@${comment.author.login}`} (${comment.createdAt}):\n`
        + comment.body.split('\n').map(line => line.trim() === '' ? '>' : `> ${line}`).join('\n')).join('\n');
    const link = thread.comments[0]?.url ?? url;
    return `## Review Thread ${index}\nFile: ${thread.path}\n${where}\nState: ${state}\nSource: ${link}\n${hunk}Comments:\n${comments}`;
}
