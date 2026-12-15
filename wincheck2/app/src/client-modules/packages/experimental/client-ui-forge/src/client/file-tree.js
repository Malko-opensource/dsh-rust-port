import { assertNever } from "../../../../util/values/src/index.js";
function childrenOf(directory) {
    const directories = [...directory.directories.values()].map((child) => {
        let leaf = child;
        let name = child.name;
        while (leaf.files.length === 0 && leaf.directories.size === 1) {
            for (const next of leaf.directories.values()) {
                name += `/${next.name}`;
                leaf = next;
            }
        }
        return { kind: 'directory', path: leaf.path, name, children: childrenOf(leaf) };
    });
    const files = directory.files.map((file) => ({ kind: 'file', path: file.path, name: file.path.slice(file.path.lastIndexOf('/') + 1), file }));
    const ordered = (nodes) => nodes.sort((a, b) => a.name < b.name ? -1 : a.name > b.name ? 1 : 0);
    return [...ordered(directories), ...ordered(files)];
}
export function changedFileTree(files) {
    const root = { path: '', name: '', directories: new Map(), files: [] };
    for (const file of files) {
        let directory = root;
        for (const name of file.path.split('/').slice(0, -1)) {
            let child = directory.directories.get(name);
            if (child === undefined) {
                child = { path: directory.path === '' ? name : `${directory.path}/${name}`, name, directories: new Map(), files: [] };
                directory.directories.set(name, child);
            }
            directory = child;
        }
        directory.files.push(file);
    }
    return childrenOf(root);
}
export function filesInTreeOrder(nodes) {
    return nodes.flatMap((node) => {
        switch (node.kind) {
            case 'file': return [node.file];
            case 'directory': return filesInTreeOrder(node.children);
            default: return assertNever(node, 'ChangedFileNode');
        }
    });
}
export function viewedNodes(nodes, viewed) {
    const done = new Set();
    const visit = (node) => {
        switch (node.kind) {
            case 'file':
                if (!viewed.has(node.path))
                    return false;
                break;
            case 'directory': {
                const children = node.children.map(visit);
                if (!children.every(Boolean))
                    return false;
                break;
            }
            default: return assertNever(node, 'ChangedFileNode');
        }
        done.add(node.path);
        return true;
    };
    for (const node of nodes)
        visit(node);
    return done;
}
export function filterFileTree(nodes, query) {
    const needle = query.trim().toLowerCase();
    if (needle === '')
        return nodes;
    return nodes.flatMap((node) => {
        if (node.kind === 'file')
            return [node.path, node.file.previousPath ?? ''].some(path => path.toLowerCase().includes(needle)) ? [node] : [];
        const children = filterFileTree(node.children, needle);
        return children.length === 0 ? [] : [{ ...node, children }];
    });
}
