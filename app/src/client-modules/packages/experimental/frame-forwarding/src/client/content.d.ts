import type { FrameContentView, FrameContentWindow } from "./api.js";
export interface ContentState {
    readonly view: FrameContentView;
    readonly windows: readonly (FrameContentWindow & {
        readonly generation: number;
    })[];
}
export declare function validateView(view: FrameContentView): void;
export declare function validateWindow(window: FrameContentWindow): void;
export declare function contentFrame(window: FrameContentWindow, view: FrameContentView): FrameContentWindow;
