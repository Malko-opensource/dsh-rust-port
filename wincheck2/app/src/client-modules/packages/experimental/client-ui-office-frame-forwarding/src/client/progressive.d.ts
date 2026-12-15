import type { OfficeDocumentInfo, OfficePagePreviewReply, Rect } from "../../../../../../gateway/declarations/packages/experimental/client-ui-office-frame-forwarding/src/types.js";
export interface PreviewPage extends Rect {
    index: number;
    part?: number;
}
export declare function previewPages(info: OfficeDocumentInfo): PreviewPage[];
export declare function pageOrder(count: number, anchor: number): number[];
export declare function visiblePage(pages: readonly PreviewPage[], top: number, part: number): number;
export declare class ProgressivePages {
    private readonly layer;
    readonly pages: readonly PreviewPage[];
    private readonly load;
    private readonly ready;
    private readonly failure;
    private readonly canvases;
    private readonly styles;
    private readonly sizes;
    private order;
    private zoom;
    private part;
    private enabled;
    private disposed;
    private scheduled;
    private running;
    private epoch;
    private hole;
    constructor(layer: HTMLDivElement, pages: readonly PreviewPage[], maxBytes: number, load: (page: PreviewPage, width: number, height: number) => Promise<Pick<OfficePagePreviewReply, 'width' | 'height' | 'rgba'>>, ready: (page: number) => void, failure: (error: unknown) => void);
    viewport(anchor: number, zoom: number, part: number, loadSlide?: boolean): void;
    private position;
    private schedule;
    private start;
    private paint;
    content(displayed: Rect | undefined, visible: Rect): void;
    pause(): Promise<void>;
    dispose(): Promise<void>;
}
