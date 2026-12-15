import type { DockZone, FloatRect, PaneId } from "../contract/types.js";
export interface Rect {
    readonly x: number;
    readonly y: number;
    readonly width: number;
    readonly height: number;
}
export type DropTarget = {
    readonly kind: 'strip';
    readonly paneId: PaneId;
    readonly index: number;
} | {
    readonly kind: 'zone';
    readonly paneId: PaneId;
    readonly zone: DockZone;
};
export declare function containsPoint(rect: Rect, x: number, y: number): boolean;
export declare function zoneInRect(rect: Rect, x: number, y: number, edge?: number): DockZone;
export declare function insertionIndex(tabRects: readonly Rect[], x: number): number;
export interface PaneMeasure {
    readonly pane: Rect;
    readonly strip: Rect;
    readonly chipsWidth: number;
    readonly fillWidth: number;
    readonly splitControlWidth?: number;
}
export interface SplitMinimums {
    readonly divider: number;
    readonly chip: number;
    readonly body: number;
}
export declare const SPLIT_MINIMUMS: SplitMinimums;
export interface HalvesFit {
    readonly row: boolean;
    readonly column: boolean;
}
export declare function halvesFit(measure: PaneMeasure, minimums?: SplitMinimums): HalvesFit;
export declare const DRAG_THRESHOLD = 4;
export declare function passedThreshold(startX: number, startY: number, x: number, y: number): boolean;
export declare function dividerSizes(sizes: readonly number[], index: number, delta: number): number[];
export interface Size {
    readonly width: number;
    readonly height: number;
}
export declare function movedRect(rect: FloatRect, dx: number, dy: number): FloatRect;
export declare function resizedRect(rect: FloatRect, dx: number, dy: number, min: Size): FloatRect;
export interface FloatBounds {
    readonly top: number;
    readonly width: number;
    readonly height: number;
}
export declare const FLOAT_RESISTANCE = 120;
export declare function legalFloatRect(rect: FloatRect, bounds: FloatBounds): FloatRect;
export declare function resistedRect(desired: FloatRect, bounds: FloatBounds): FloatRect;
export declare function unresistedRect(drawn: FloatRect, bounds: FloatBounds): FloatRect;
export declare function boundedResize(rect: FloatRect, bounds: FloatBounds, min: Size): FloatRect;
export declare function floatRectAt(x: number, y: number, size: Size): FloatRect;
