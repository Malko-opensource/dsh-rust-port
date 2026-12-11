export const INSPECTOR_ROW_HEIGHT = 30;
export class InspectorTableLayout {
    hierarchy;
    items;
    preservedCollapse;
    bottomPadding;
    scrollOffset;
    minimumExtent;
    rowIndexes = new Map();
    constructor(hierarchy, previous, viewport = { offset: 0, height: 0 }, anchor) {
        this.hierarchy = hierarchy;
        for (const [rowIndex, row] of hierarchy.rows.entries()) {
            this.rowIndexes.set(row.key, rowIndex);
        }
        this.items = hierarchy.rows.map((row, rowIndex) => ({ key: row.key, rowIndex, row, size: INSPECTOR_ROW_HEIGHT }));
        this.preservedCollapse = previous !== undefined && hierarchy.rows.length < previous.hierarchy.rows.length
            && hierarchy.rows.some(row => row.disclosure === 'closed'
                && previous.hierarchy.rows[previous.rowIndexes.get(row.key) ?? -1]?.disclosure === 'open');
        const anchorIndex = anchor === undefined ? undefined : this.rowIndexes.get(anchor.key);
        this.scrollOffset = anchor !== undefined && anchorIndex !== undefined
            ? Math.max(0, (anchorIndex + 1) * INSPECTOR_ROW_HEIGHT - anchor.top)
            : this.preservedCollapse && previous !== undefined ? this.anchorOffset(previous, viewport.offset) : undefined;
        const natural = (this.items.length + 1) * INSPECTOR_ROW_HEIGHT;
        const minimum = this.scrollOffset === undefined ? previous?.minimumExtent ?? 0
            : Math.max(this.scrollOffset + viewport.height, (previous?.minimumExtent ?? 0) + this.scrollOffset - viewport.offset);
        this.minimumExtent = minimum > natural ? minimum : 0;
        this.bottomPadding = Math.max(0, this.minimumExtent - natural);
    }
    stickyIndexes(itemIndex) {
        return this.hierarchy.stickyIndexes(itemIndex);
    }
    stickyIndexesAtOffset(offset) {
        const indexes = [];
        const first = Math.max(0, Math.floor(offset / INSPECTOR_ROW_HEIGHT));
        while (indexes.length < this.items.length) {
            const candidate = Math.min(this.items.length - 1, first + indexes.length);
            const ancestors = this.stickyIndexes(candidate);
            const next = ancestors[indexes.length];
            if (next === undefined || indexes.some((index, level) => ancestors[level] !== index))
                break;
            indexes.push(next);
        }
        return indexes;
    }
    anchorOffset(previous, offset) {
        const first = Math.max(0, Math.min(previous.items.length - 1, Math.floor(offset / INSPECTOR_ROW_HEIGHT)));
        const index = Math.min(previous.items.length - 1, first + previous.stickyIndexesAtOffset(offset).length);
        const row = previous.items[index].row;
        const retained = this.rowIndexes.get(row.key);
        if (retained !== undefined)
            return Math.max(0, offset + (retained - index) * INSPECTOR_ROW_HEIGHT);
        const ancestors = previous.stickyIndexes(index);
        for (let level = ancestors.length - 1; level >= 0; level--) {
            const parent = previous.items[ancestors[level]].row;
            const next = this.rowIndexes.get(parent.key);
            if (next !== undefined)
                return Math.max(0, (next - level) * INSPECTOR_ROW_HEIGHT);
        }
        return 0;
    }
}
