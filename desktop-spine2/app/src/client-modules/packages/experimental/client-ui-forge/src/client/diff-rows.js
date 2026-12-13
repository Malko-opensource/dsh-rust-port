export const EXPAND_STEP = 20;
const NO_FOLDS = new Set();
function drawn(text) {
    return text.endsWith('\r') ? text.slice(0, -1) : text;
}
export function hunkRows(hunk) {
    let oldNo = hunk.oldStart;
    let newNo = hunk.newStart;
    const rows = [];
    for (const line of hunk.lines) {
        const sign = line.charAt(0);
        const text = drawn(line.slice(1));
        if (sign === '+')
            rows.push({ kind: 'add', old: null, new: newNo++, text });
        else if (sign === '-')
            rows.push({ kind: 'del', old: oldNo++, new: null, text });
        else if (sign !== '\\')
            rows.push({ kind: 'context', old: oldNo++, new: newNo++, text });
    }
    return rows;
}
export function splitRows(rows) {
    const paired = [];
    let deleted = [];
    let added = [];
    const flush = () => {
        for (let at = 0; at < Math.max(deleted.length, added.length); at++) {
            paired.push({ left: deleted[at] ?? null, right: added[at] ?? null });
        }
        deleted = [];
        added = [];
    };
    for (const row of rows) {
        switch (row.kind) {
            case 'del':
                if (added.length > 0)
                    flush();
                deleted.push({ kind: 'del', no: row.old, text: row.text });
                break;
            case 'add':
                added.push({ kind: 'add', no: row.new, text: row.text });
                break;
            case 'context':
                flush();
                paired.push({ left: { kind: 'context', no: row.old, text: row.text }, right: { kind: 'context', no: row.new, text: row.text } });
                break;
        }
    }
    flush();
    return paired;
}
export function textLines(text) {
    const lines = text.split('\n');
    if (lines.at(-1) === '')
        lines.pop();
    return lines;
}
export function matchesHunks(lines, hunks) {
    return hunks.every((hunk) => {
        let at = hunk.newStart - 1;
        for (const line of hunk.lines) {
            const sign = line.charAt(0);
            if (sign === '-' || sign === '\\')
                continue;
            if (lines[at] !== line.slice(1))
                return false;
            at++;
        }
        return true;
    });
}
function endsNewSide(hunk) {
    let previous = '-';
    for (const line of hunk.lines) {
        if (line.startsWith('\\') && !previous.startsWith('-'))
            return true;
        previous = line;
    }
    return false;
}
export function segmentsOf(file, lines, open, folded = NO_FOLDS) {
    const segments = [];
    let rows = [];
    const flush = () => {
        if (rows.length > 0)
            segments.push({ kind: 'rows', rows });
        rows = [];
    };
    const context = (known, first, last, offset) => {
        for (const [at, text] of known.slice(first - 1, last).entries()) {
            rows.push({ kind: 'context', old: first + at + offset, new: first + at, text: drawn(text) });
        }
    };
    const gap = (index, from, to, offset) => {
        const edge = index === 0 ? 'leading' : index === file.hunks.length ? 'trailing' : 'middle';
        const reveal = open.get(index);
        if (lines === undefined || to === null || reveal === undefined) {
            flush();
            segments.push({ kind: 'gap', index, count: to === null ? null : to - from + 1, edge, from, to, offset });
            return;
        }
        const total = to - from + 1;
        const top = Math.min(reveal.top, total);
        const bottom = Math.min(reveal.bottom, total - top);
        context(lines, from, from + top - 1, offset);
        if (top + bottom < total) {
            flush();
            segments.push({ kind: 'gap', index, count: total - top - bottom, edge, from: from + top, to: to - bottom, offset });
        }
        context(lines, to - bottom + 1, to, offset);
    };
    let newEnd = 0;
    let oldEnd = 0;
    let run = null;
    for (const [index, hunk] of file.hunks.entries()) {
        if (run !== null && folded.has(index))
            run.push(index);
        else {
            run = null;
            if (hunk.newStart - 1 > newEnd)
                gap(index, newEnd + 1, hunk.newStart - 1, hunk.oldStart - hunk.newStart);
            if (folded.has(index)) {
                flush();
                run = [index];
                segments.push({ kind: 'folded', hunks: run });
            }
            else
                rows.push(...hunkRows(hunk));
        }
        newEnd = hunk.newStart + hunk.newLines - 1;
        oldEnd = hunk.oldStart + hunk.oldLines - 1;
    }
    const last = file.hunks.at(-1);
    if (last !== undefined && file.status !== 'added' && file.status !== 'deleted' && !endsNewSide(last)) {
        if (lines === undefined)
            gap(file.hunks.length, newEnd + 1, null, oldEnd - newEnd);
        else if (lines.length > newEnd)
            gap(file.hunks.length, newEnd + 1, lines.length, oldEnd - newEnd);
    }
    flush();
    return segments;
}
export function revealGap(open, index, expansion) {
    const previous = open?.get(index) ?? { top: 0, bottom: 0 };
    const next = expansion === 'all' ? { top: Number.POSITIVE_INFINITY, bottom: 0 }
        : expansion === 'down' ? { ...previous, top: previous.top + EXPAND_STEP } : { ...previous, bottom: previous.bottom + EXPAND_STEP };
    return new Map([...open ?? [], [index, next]]);
}
export function hidesLine(gap, side, line) {
    const at = side === 'L' ? line - gap.offset : line;
    return at >= gap.from && (gap.to === null || at <= gap.to);
}
export function drawnLines(file) {
    let count = 0;
    for (const hunk of file.hunks) {
        for (const line of hunk.lines) {
            if (!line.startsWith('\\'))
                count++;
        }
    }
    return count;
}
