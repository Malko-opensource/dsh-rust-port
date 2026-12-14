export function selectReviewLines(file, side, from, to) {
    const startLine = Math.min(from, to);
    const endLine = Math.max(from, to);
    const hunk = file.hunks.find((item) => {
        const start = side === 'L' ? item.oldStart : item.newStart;
        const count = side === 'L' ? item.oldLines : item.newLines;
        return startLine >= start && endLine < start + count;
    });
    if (hunk === undefined)
        return undefined;
    const oldStart = hunk.oldLines === 0 ? hunk.oldStart - 1 : hunk.oldStart;
    const newStart = hunk.newLines === 0 ? hunk.newStart - 1 : hunk.newStart;
    return {
        path: file.path, side, startLine, endLine, body: '',
        hunk: [`@@ -${oldStart},${hunk.oldLines} +${newStart},${hunk.newLines} @@`, ...hunk.lines].join('\n'),
    };
}
export function reviewRange(comment) {
    return `${comment.side}${comment.startLine}${comment.endLine === comment.startLine ? '' : `–${comment.endLine}`}`;
}
export function reviewQuoteSummary(comment) {
    const range = reviewRange(comment);
    return { label: `${comment.path.slice(comment.path.lastIndexOf('/') + 1)} ${range}`, title: comment.path, detail: range, body: comment.body };
}
export function formatReviewComment(selection, index) {
    const { source, comment } = selection;
    const range = comment.startLine === comment.endLine ? String(comment.startLine) : `${comment.startLine}-${comment.endLine}`;
    const fence = '`'.repeat(Math.max(3, ...Array.from(comment.hunk.matchAll(/`+/g), match => match[0].length + 1)));
    const commits = source.commits === null ? ''
        : `\nCommits: ${source.commits.from === source.commits.to ? source.commits.from : `${source.commits.from}^..${source.commits.to}`}`;
    const origin = source.kind === 'change' ? `Source: ${source.url}\nCommit: ${source.headSha}${commits}`
        : `Source: Local (${source.scope})${headLines(source.head)}${source.base === null ? '' : `\nBase: ${source.base}`}${commits}`;
    return `## User Comment ${index}\nFile: ${comment.path}\nSide: ${comment.side}\nLines: ${range}\n${origin}\nDiff hunk:\n${fence}diff\n${comment.hunk}\n${fence}\nComment:\n${comment.body}`;
}
function headLines(head) {
    if (head === undefined)
        return '';
    return head.root === null ? `\nBranch: ${head.name} (committed content)` : `\nWorktree: ${head.root}\nBranch: ${head.name}`;
}
export function reviewMatches(selection, source, file) {
    if (selection.source.kind === 'change' && (source.kind !== 'change' || source.headSha !== selection.source.headSha))
        return false;
    const comment = selection.comment;
    return selectReviewLines(file, comment.side, comment.startLine, comment.endLine)?.hunk === comment.hunk;
}
export const INPUT_QUOTE_COPY = { add: 'review.addToInput', added: 'review.quoted', failed: 'review.inputFailed' };
export function settleQuote(result, done) {
    if (typeof result === 'boolean') {
        done(result);
        return;
    }
    void result.then(done, () => { done(false); });
}
