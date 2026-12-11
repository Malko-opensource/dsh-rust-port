const WHOLE_CHARACTERS = 400;
const WHOLE_LINES = 6;
export function activityEntries(items) {
    const entries = [];
    const seen = new Map();
    const keyOf = (name) => {
        const count = seen.get(name) ?? 0;
        seen.set(name, count + 1);
        return count === 0 ? name : `${name}#${count}`;
    };
    let run = null;
    for (const item of items) {
        if (item.kind !== 'commit') {
            run = null;
            entries.push({ kind: 'item', key: keyOf(`${item.kind}:${item.at}:${item.actor?.login ?? ''}`), item });
        }
        else if (run === null) {
            run = [item];
            entries.push({ kind: 'commits', key: keyOf(`commits:${item.sha}`), commits: run });
        }
        else {
            run.push(item);
        }
    }
    return entries;
}
export function longBody(body) {
    return body.length > WHOLE_CHARACTERS || body.split('\n').length > WHOLE_LINES;
}
