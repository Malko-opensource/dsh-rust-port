import type { LayoutOp, LayoutState } from "../../../../../../../client-modules/packages/client/ui-dockkit/src/client/contract/types.js";
export interface HistoryEntry {
    readonly ops: readonly LayoutOp[];
    readonly inverse: readonly LayoutOp[];
}
export interface History {
    readonly entries: readonly HistoryEntry[];
    readonly cursor: number;
}
export declare const EMPTY_HISTORY: History;
export interface HistoryStep {
    readonly history: History;
    readonly state: LayoutState;
}
export declare function isFocusOp(op: LayoutOp): boolean;
export declare function canStepBack(history: History): boolean;
export declare function canStepForward(history: History): boolean;
export declare function recordedOps(history: History): readonly LayoutOp[];
export declare function record(history: History, state: LayoutState, ops: readonly LayoutOp[]): HistoryStep;
export declare function stepBack(history: History, state: LayoutState): HistoryStep | undefined;
export declare function stepForward(history: History, state: LayoutState): HistoryStep | undefined;
export declare class Sequencer {
    private current;
    private recorded;
    constructor(initial: LayoutState);
    get state(): LayoutState;
    get history(): History;
    get ops(): readonly LayoutOp[];
    get cursor(): number;
    get canUndo(): boolean;
    get canRedo(): boolean;
    dispatch(op: LayoutOp): LayoutState;
    dispatchAll(ops: readonly LayoutOp[]): LayoutState;
    undo(): boolean;
    redo(): boolean;
}
