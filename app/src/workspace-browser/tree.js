export function EmptyAccessory() {
    return null;
}
export const byName = new Intl.Collator(undefined, { numeric: true, sensitivity: 'base' });
export function parentOf(path, root) {
    const slash = path.lastIndexOf('/');
    return slash < 0 ? root : path.slice(0, slash);
}
export function levelsOf(entries, root) {
    const byPath = new Map();
    for (const entry of entries)
        if (entry.path !== root && !byPath.has(entry.path))
            byPath.set(entry.path, entry);
    for (const entry of entries) {
        if (entry.path === root)
            continue;
        for (let parent = parentOf(entry.path, root); parent !== root && parent !== '' && !byPath.has(parent); parent = parentOf(parent, root)) {
            byPath.set(parent, { path: parent, name: parent.slice(parent.lastIndexOf('/') + 1), meta: { kind: 'directory' } });
        }
    }
    const groups = new Map();
    for (const entry of byPath.values()) {
        const parent = parentOf(entry.path, root);
        const group = groups.get(parent);
        if (group === undefined)
            groups.set(parent, [entry]);
        else
            group.push(entry);
    }
    const levels = new Map();
    for (const [parent, group] of groups) {
        levels.set(parent, group.map(entry => ({ entry, kind: entry.meta?.kind ?? (groups.has(entry.path) ? 'directory' : 'file') })));
    }
    return levels;
}
export function orderOf(level) {
    return level.map((node, index) => ({ node, index })).sort(({ node: left }, { node: right }) => {
        const group = Number(right.kind === 'directory') - Number(left.kind === 'directory');
        return group !== 0 ? group : byName.compare(left.entry.name, right.entry.name);
    }).map(({ index }) => index);
}
export const NO_ENTRIES = [];
