import type { InspectorRow, InspectorTableHierarchy } from "./table-model.js";
export declare const INSPECTOR_ROW_HEIGHT = 30;
export type InspectorTableItem = {
    readonly key: string;
    readonly rowIndex: number;
    readonly size: number;
    readonly row: InspectorRow;
};
export interface InspectorViewport {
    readonly offset: number;
    readonly height: number;
}
export interface InspectorRowAnchor {
    readonly key: string;
    readonly top: number;
}
export declare class InspectorTableLayout {
    private readonly hierarchy;
    readonly items: readonly InspectorTableItem[];
    readonly preservedCollapse: boolean;
    readonly bottomPadding: number;
    readonly scrollOffset: number | undefined;
    private readonly minimumExtent;
    private readonly rowIndexes;
    constructor(hierarchy: InspectorTableHierarchy, previous?: InspectorTableLayout, viewport?: InspectorViewport, anchor?: InspectorRowAnchor);
    stickyIndexes(itemIndex: number): readonly number[];
    stickyIndexesAtOffset(offset: number): readonly number[];
    private anchorOffset;
}
