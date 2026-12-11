import { childPath } from "./store.js";
export function buildSearchTree(root, entries) {
    const children = new Map([[root, new Map()]]);
    const directory = (path) => {
        const names = children.get(path) ?? new Map();
        children.set(path, names);
        return names;
    };
    for (const entry of entries) {
        const parts = entry.path.split('/');
        let parent = root;
        for (const [index, name] of parts.entries()) {
            const type = index === parts.length - 1 ? entry.type : 'directory';
            const names = directory(parent);
            if (type === 'directory' || !names.has(name))
                names.set(name, type);
            parent = childPath(parent, name);
            if (type === 'directory')
                directory(parent);
        }
    }
    const levels = {};
    for (const [path, names] of children) {
        const level = { entries: [...names].map(([name, type]) => ({ name, type })), truncated: false };
        levels[path] = { kind: 'ready', level };
    }
    return { autoRefresh: false, root, levels, expanded: [...children.keys()] };
}
export function matchRanges(name, query) {
    if (query === '')
        return [];
    const pattern = new RegExp(query.replace(/[.*+?^${}()|[\]\\]/g, '\\$&'), 'giu');
    return [...name.matchAll(pattern)].map(match => [match.index, match.index + match[0].length]);
}
