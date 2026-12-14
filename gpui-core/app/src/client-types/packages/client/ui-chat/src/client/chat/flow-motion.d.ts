import { type RefObject } from "../../../../../../../presentation-types.js";
export interface FlowMotionRows {
    collapse(element: HTMLElement, done: () => void): void;
    reveal(element: HTMLElement): void;
    cancelMotion(element: HTMLElement): void;
    hideNow?(element: HTMLElement, commit: () => void): void;
}
export interface InputFoldBox {
    readonly element: HTMLElement;
    readonly height: number;
    readonly marginTop: number;
    readonly closing: boolean;
}
export interface InputFoldDriver {
    begin(boxes: readonly InputFoldBox[]): ReadonlySet<HTMLElement>;
    prepare(progress: number, cancelled: boolean): void;
    frame(progress: number, cancelled: boolean): number;
    finish(cancelled: boolean): void;
}
export interface FlowMotion extends FlowMotionRows {
    active(): boolean;
    foldActive(): boolean;
    onFoldIdle(listener: () => void): () => void;
    cancelInput(): void;
    resumeInput(): void;
    inputActive(): boolean;
    clear(): void;
}
export declare function motionEnabled(element: HTMLElement): boolean;
export declare function hiddenOrCollapsing(element: HTMLElement): boolean;
export declare function createFlowMotion(driver: () => InputFoldDriver | null, foldingChanged: (active: boolean) => void, beforeInstantHide?: (element: HTMLElement) => void): FlowMotion;
export declare function useFlowHidden(hidden: boolean, reveal: () => void, motion: FlowMotionRows | undefined): RefObject<HTMLDivElement | null>;
export declare function useMotionHidden(ref: RefObject<HTMLElement | null>, hidden: boolean, motion: FlowMotionRows): void;
