import type { OfficeViewport } from "../../../../../../gateway/declarations/packages/experimental/client-ui-office-frame-forwarding/src/types.js";
interface Anchor {
    x: number;
    y: number;
    left: number;
    top: number;
}
export declare function restoreZoomAnchor(element: HTMLDivElement, zoom: number, anchor: Anchor): void;
export declare function documentViewport(scroll: Pick<HTMLDivElement, 'scrollLeft' | 'scrollTop' | 'clientWidth' | 'clientHeight'>, zoom: number, scale: {
    pixelSize: number;
    twipSize: number;
}): OfficeViewport;
export declare function fitZoom(document: {
    width: number;
    height: number;
}, viewport: {
    width: number;
    height: number;
}, mode: 'width' | 'page'): number;
export declare function bindPinchZoom(element: HTMLDivElement, read: () => {
    zoom: number;
    enabled: boolean;
}, update: (zoom: number, anchor: Anchor) => void): () => void;
export {};
