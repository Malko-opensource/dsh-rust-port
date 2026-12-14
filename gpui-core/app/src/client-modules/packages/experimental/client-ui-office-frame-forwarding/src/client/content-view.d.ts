import type { FrameContentView } from "../../../frame-forwarding/src/client/index.js";
export declare function measureContentView(mount: HTMLElement, document: HTMLElement, zoom: number): FrameContentView;
export declare function contentPoint(view: FrameContentView, mount: Pick<DOMRect, 'left' | 'top'>, clientX: number, clientY: number): {
    x: number;
    y: number;
};
