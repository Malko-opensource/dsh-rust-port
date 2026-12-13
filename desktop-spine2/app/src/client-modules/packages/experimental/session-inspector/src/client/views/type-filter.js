export class InspectorTypeFilter {
    query;
    needle;
    constructor(query) {
        this.query = query.trim().replace(/^\*+|\*+$/g, '').trim();
        this.needle = this.query.toLowerCase();
    }
    get active() { return this.needle !== ''; }
    matches(type) {
        return !this.active || (type !== undefined && type.toLowerCase().includes(this.needle));
    }
    apply(rows, typeOf) {
        if (!this.active)
            return { rows, matches: new Set(rows.map(row => row.key)) };
        const matches = new Set(rows.filter(row => this.matches(typeOf(row.key))).map(row => row.key));
        const byKey = new Map(rows.map(row => [row.key, row]));
        const retained = new Set(matches);
        for (const key of matches) {
            let parent = byKey.get(key)?.parent;
            while (parent !== undefined && !retained.has(parent)) {
                retained.add(parent);
                parent = byKey.get(parent)?.parent;
            }
        }
        const branches = new Set();
        for (const key of retained) {
            const parent = byKey.get(key)?.parent;
            if (parent !== undefined)
                branches.add(parent);
        }
        return { matches, rows: rows.filter(row => retained.has(row.key)).map((row) => {
                const { disclosure: _disclosure, ...plain } = row;
                return branches.has(row.key) ? { ...plain, disclosure: 'open' } : plain;
            }) };
    }
    async suggest(rows, typeOf) {
        await Promise.resolve();
        const types = new Set();
        for (const row of rows) {
            const type = typeOf(row.key);
            if (type !== undefined && this.matches(type))
                types.add(type);
        }
        return [...types].sort();
    }
}
