export const MAX_RENDERED_LINES = 5000;

export function hunkRows(hunk) {
    let oldNo = hunk.oldStart;
    let newNo = hunk.newStart;
    return hunk.lines.map((line) => {
        const text = line.slice(1);
        switch (line[0]) {
            case '+': return { kind: 'add', old: undefined, new: newNo++, text };
            case '-': return { kind: 'del', old: oldNo++, new: undefined, text };
            default: return { kind: 'context', old: oldNo++, new: newNo++, text };
        }
    });
}

export function splitRows(hunk) {
    const rows = [];
    let dels = [];
    let adds = [];
    const flush = () => {
        for (let at = 0; at < Math.max(dels.length, adds.length); at += 1) {
            const left = dels[at];
            const right = adds[at];
            rows.push({ ...left === undefined ? {} : { left }, ...right === undefined ? {} : { right } });
        }
        dels = [];
        adds = [];
    };
    for (const row of hunkRows(hunk)) {
        if (row.kind === 'del')
            dels.push({ no: row.old, text: row.text, kind: 'del' });
        else if (row.kind === 'add')
            adds.push({ no: row.new, text: row.text, kind: 'add' });
        else {
            flush();
            rows.push({ left: { no: row.old, text: row.text, kind: 'context' }, right: { no: row.new, text: row.text, kind: 'context' } });
        }
    }
    flush();
    return rows;
}

export function renderedHunks(hunks) {
    let budget = MAX_RENDERED_LINES;
    const kept = [];
    for (const hunk of hunks) {
        if (budget === 0)
            return { hunks: kept, truncated: true };
        kept.push(hunk.lines.length <= budget ? hunk : { ...hunk, lines: hunk.lines.slice(0, budget) });
        budget -= Math.min(budget, hunk.lines.length);
    }
    return { hunks: kept, truncated: hunks.some((hunk, at) => kept[at] !== hunk) };
}
