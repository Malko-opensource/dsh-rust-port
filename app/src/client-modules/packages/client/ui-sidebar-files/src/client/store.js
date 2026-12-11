import { defineStore } from "../../../../../../ported/packages/client/store/src/index.ts";
import { isAbsoluteWorkspacePath, parseFileAddress } from "../../../../../../ported/packages/util/workspace-path/src/index.ts";
export const DEFAULT_NAVIGATOR_WIDTH = 260;
const NAVIGATOR_MINIMUM = 180;
const ROW_REMAINDER = 120;
export const PUSH_FROM = 560;
const PREVIEW_MINIMUM = 320;
const PUSH_MARGINS = 16;
export function navigatorGeometry(available, width) {
    if (available === undefined) {
        const drawn = Math.max(NAVIGATOR_MINIMUM, width);
        return { minimum: NAVIGATOR_MINIMUM, maximum: drawn, width: drawn };
    }
    const maximum = Math.max(0, available - (available >= PUSH_FROM ? PUSH_MARGINS + PREVIEW_MINIMUM : ROW_REMAINDER));
    const minimum = Math.min(NAVIGATOR_MINIMUM, maximum);
    return { minimum, maximum, width: Math.min(Math.max(minimum, width), maximum) };
}
export function childPath(parent, name) {
    return `${parent.replace(/[/\\]+$/, '')}/${name}`;
}
function windowsRoot(root) {
    const path = root.replace(/\\/g, '/');
    return /^[A-Za-z]:\//.test(path) || path.startsWith('//');
}
export function locateFile(tree, relativePath) {
    const caseless = windowsRoot(tree.root);
    const parts = relativePath.split('/');
    const ancestors = [];
    let parent = tree.root;
    for (const [index, part] of parts.entries()) {
        const level = tree.levels[parent];
        if (level?.kind !== 'ready')
            return { ancestors, current: undefined, pending: level === undefined || level.kind === 'loading' };
        const type = index === parts.length - 1 ? 'file' : 'directory';
        const candidates = level.level.entries.filter(entry => entry.type === type);
        const entry = candidates.find(candidate => candidate.name === part)
            ?? (caseless ? candidates.find(candidate => candidate.name.toLowerCase() === part.toLowerCase()) : undefined);
        if (entry === undefined)
            return { ancestors, current: undefined, pending: level.refreshing === true };
        const path = childPath(parent, entry.name);
        if (type === 'directory')
            ancestors.push({ parent, path });
        parent = path;
    }
    return { ancestors, current: parent, pending: false };
}
export function relativeFileOf(address, sessionId, root) {
    const file = parseFileAddress(address);
    if (file?.scope !== 'session' || file.sessionId !== sessionId)
        return undefined;
    const path = file.path.replace(/\\/g, '/');
    const normalized = isAbsoluteWorkspacePath(path) ? underRoot(path, root) : path;
    if (normalized === undefined || normalized === '' || isAbsoluteWorkspacePath(normalized))
        return undefined;
    return normalized.split('/').some(part => part === '' || part === '.' || part === '..') ? undefined : normalized;
}
function underRoot(path, root) {
    const prefix = `${root.replace(/\\/g, '/').replace(/\/+$/, '')}/`;
    const head = path.slice(0, prefix.length);
    const caseless = windowsRoot(prefix);
    return (caseless ? head.toLowerCase() === prefix.toLowerCase() : head === prefix) ? path.slice(prefix.length) : undefined;
}
function pane(state, paneId) {
    state.byPane[paneId] ??= { open: undefined, width: DEFAULT_NAVIGATOR_WIDTH, tree: undefined, query: '', searchBarOpen: false, search: undefined };
    return state.byPane[paneId];
}
function tree(state, paneId) {
    const started = state.byPane[paneId]?.tree;
    if (started === undefined)
        throw new Error(`ui-sidebar-files: no tree for pane "${paneId}"`);
    return started;
}
export function createFilesStore() {
    return defineStore({
        init: () => ({ byPane: {} }),
        actions: {
            autoRefresh: (d, paneId, enabled) => { tree(d, paneId).autoRefresh = enabled; },
            start: (d, paneId, root) => {
                pane(d, paneId).tree = { root, levels: {}, expanded: [root], autoRefresh: true };
            },
            loading: (d, paneId, path) => {
                const state = tree(d, paneId);
                const level = state.levels[path];
                if (level?.kind !== 'ready')
                    state.levels[path] = { kind: 'loading' };
                else if (level.refreshing !== true)
                    state.levels[path] = { ...level, refreshing: true };
            },
            loaded: (d, paneId, path, level) => {
                const state = tree(d, paneId);
                const previous = state.levels[path];
                if (previous?.kind === 'ready') {
                    const directories = new Set(level.entries.filter(entry => entry.type === 'directory').map(entry => entry.name));
                    for (const entry of previous.level.entries) {
                        if (entry.type !== 'directory' || directories.has(entry.name))
                            continue;
                        const removed = childPath(path, entry.name);
                        state.expanded = state.expanded.filter(value => value !== removed && !value.startsWith(`${removed}/`));
                        state.levels = Object.fromEntries(Object.entries(state.levels)
                            .filter(([key]) => key !== removed && !key.startsWith(`${removed}/`)));
                    }
                }
                state.levels[path] = { kind: 'ready', level };
            },
            failed: (d, paneId, path, failure) => {
                const state = tree(d, paneId);
                const level = state.levels[path];
                state.levels[path] = level?.kind === 'ready'
                    ? { kind: 'ready', level: level.level, failure }
                    : { kind: 'failed', failure };
                const below = `${path.replace(/[/\\]+$/, '')}/`;
                for (const [key, kept] of Object.entries(state.levels)) {
                    if (!key.startsWith(below) || kept.kind !== 'ready' || kept.refreshing !== true)
                        continue;
                    state.levels[key] = kept.failure === undefined
                        ? { kind: 'ready', level: kept.level }
                        : { kind: 'ready', level: kept.level, failure: kept.failure };
                }
            },
            toggled: (d, paneId, path) => {
                const state = tree(d, paneId);
                const at = state.expanded.indexOf(path);
                if (at >= 0)
                    state.expanded.splice(at, 1);
                else
                    state.expanded.push(path);
            },
            shown: (d, paneId, open) => { pane(d, paneId).open = open; },
            searchBarShown: (d, paneId, open) => { pane(d, paneId).searchBarOpen = open; },
            resized: (d, paneId, width) => { pane(d, paneId).width = width; },
            forget: (d, paneId) => {
                d.byPane = Object.fromEntries(Object.entries(d.byPane).filter(([id]) => id !== paneId));
            },
            queried: (d, paneId, query) => {
                const state = pane(d, paneId);
                state.query = query;
                if (query.trim() === '')
                    state.search = undefined;
            },
            searching: (d, paneId) => {
                const state = d.byPane[paneId];
                const result = state?.search?.result;
                if (state !== undefined && state.query.trim() !== '') {
                    state.search = { pending: true, result: result?.kind === 'failed' ? undefined : result };
                }
            },
            searched: (d, paneId, result) => {
                const state = d.byPane[paneId];
                if (state !== undefined && state.query.trim() !== '')
                    state.search = { pending: false, result };
            },
            searchToggled: (d, paneId, path) => {
                const result = d.byPane[paneId]?.search?.result;
                if (result?.kind !== 'found')
                    return;
                const at = result.tree.expanded.indexOf(path);
                if (at >= 0)
                    result.tree.expanded.splice(at, 1);
                else
                    result.tree.expanded.push(path);
            },
        },
    });
}
