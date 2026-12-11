export function inspectorRowCollapsed(row, choices) {
    const choice = choices.get(row.key);
    return choice !== undefined && choice.state === row.disclosure ? choice.collapsed : row.disclosure === 'closed';
}
export class InspectorTableHierarchy {
    rows;
    byKey = new Map();
    branches = new Set();
    constructor(rows, choices) {
        const visible = [];
        let hiddenDepth;
        for (const row of rows) {
            if (row.parent !== undefined)
                this.branches.add(row.parent);
            if (row.disclosure !== undefined)
                this.branches.add(row.key);
            if (hiddenDepth !== undefined && row.depth > hiddenDepth)
                continue;
            hiddenDepth = inspectorRowCollapsed(row, choices) ? row.depth : undefined;
            this.byKey.set(row.key, visible.length);
            visible.push(row);
        }
        this.rows = visible;
    }
    isBranch(key) { return this.branches.has(key); }
    stickyIndexes(index) {
        const indexes = [];
        let row = this.rows[index];
        if (row !== undefined && this.isBranch(row.key))
            indexes.push(index);
        while (row?.parent !== undefined) {
            const parent = this.byKey.get(row.parent);
            if (parent === undefined)
                break;
            indexes.push(parent);
            row = this.rows[parent];
        }
        return indexes.reverse();
    }
}
export class InspectorRecordSource {
    source;
    project;
    previous;
    snapshot;
    constructor(source, project) {
        this.source = source;
        this.project = project;
    }
    getSnapshot = () => {
        const value = this.source.getSnapshot();
        if (value !== this.previous) {
            this.previous = value;
            this.snapshot = value === undefined ? undefined : this.project(value);
        }
        return this.snapshot;
    };
    subscribe = (listener) => this.source.subscribe(listener);
}
