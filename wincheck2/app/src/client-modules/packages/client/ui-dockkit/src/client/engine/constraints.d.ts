import type { DockZone, LayoutState, SplitAxis, SplitDirection } from "../contract/types.js";
export declare const MAX_DOCK_PANES = 4;
export declare const MIN_PANE_FRACTION = 0.12;
export declare const FLOAT_DEFAULT_SIZE: {
    readonly width: 380;
    readonly height: 300;
};
export declare const FLOAT_MIN_SIZE: {
    readonly width: 220;
    readonly height: 140;
};
export declare const DOCK_EDGE_FRACTION = 0.25;
export declare function dockPaneCount(state: LayoutState): number;
export declare function canSplit(state: LayoutState): boolean;
export declare const DOCK_ZONES: readonly DockZone[];
export declare function zoneAt(x: number, y: number, edge?: number): DockZone;
export declare function zoneSplit(zone: DockZone): {
    axis: SplitAxis;
    direction: SplitDirection;
} | undefined;
export declare function clampSizes(sizes: readonly number[], minimum?: number): number[];
