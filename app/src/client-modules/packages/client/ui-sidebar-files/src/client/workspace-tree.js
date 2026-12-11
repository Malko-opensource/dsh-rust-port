import { isHiddenEntry } from "../../../../../../ported/packages/client/ui-sidebar-files/src/client/search-rules.ts";
import { childPath } from "./store.js";
export function failureLine(t, failure) {
    switch (failure.code) {
        case 'workspace-file/not-found': return t('error.notFound');
        case 'workspace-file/outside-workspace': return t('error.outsideWorkspace');
        case 'workspace-file/not-directory': return t('error.notDirectory');
        default: return t('error.unavailable', { message: failure.message });
    }
}
export function treeRootOf(root) {
    return root.replace(/[/\\]+$/, '');
}
export function parentOf(tree, path) {
    const parent = path.slice(0, path.lastIndexOf('/'));
    return parent === treeRootOf(tree.root) ? tree.root : parent;
}
function drawnEntries(level, showHidden) {
    return showHidden ? level.entries : level.entries.filter(entry => !isHiddenEntry(entry));
}
export function workspaceEntries(levels, showHidden) {
    const ready = Object.entries(levels).flatMap(([path, level]) => level.kind === 'ready' ? [{ path, level: level.level }] : []);
    const hiddenPrefixes = showHidden ? [] : ready.flatMap(({ path, level }) => level.entries
        .filter(entry => entry.type === 'directory' && isHiddenEntry(entry)).map(entry => childPath(childPath(path, entry.name), '')));
    return ready
        .filter(({ path }) => !hiddenPrefixes.some(prefix => `${path}/`.startsWith(prefix)))
        .flatMap(({ path, level }) => drawnEntries(level, showHidden)
        .map(entry => ({ path: childPath(path, entry.name), name: entry.name, meta: { kind: entry.type } })));
}
export function workspaceDirectories(tree, t, showHidden) {
    const { root, levels, expanded } = tree;
    const directories = {};
    const keyOf = (path) => path === root ? treeRootOf(path) : path;
    for (const path of expanded)
        directories[keyOf(path)] = { loading: true };
    for (const [path, level] of Object.entries(levels)) {
        const key = keyOf(path);
        if (level.kind === 'loading')
            directories[key] = { loading: true };
        else if (level.kind === 'failed')
            directories[key] = { failure: failureLine(t, level.failure) };
        else {
            const state = {};
            if (level.failure !== undefined)
                state.failure = failureLine(t, level.failure);
            if (level.level.truncated)
                state.truncated = true;
            if (level.level.entries.length > 0 && drawnEntries(level.level, showHidden).length === 0)
                state.omitted = 'hidden';
            directories[key] = state;
        }
    }
    return directories;
}
export function searchDirectories(tree) {
    return Object.fromEntries(Object.keys(tree.levels)
        .map(path => [path === tree.root ? treeRootOf(path) : path, { omitted: 'unmatched' }]));
}
