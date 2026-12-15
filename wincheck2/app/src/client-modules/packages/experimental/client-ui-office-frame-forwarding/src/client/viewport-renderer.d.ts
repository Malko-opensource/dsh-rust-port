import type { FrameContentView, FrameContentWindow } from "../../../frame-forwarding/src/client/index.js";
import type { FrameForwardingViewport } from "../../../../../../client-types/packages/experimental/frame-forwarding/src/types.js";
import type { OfficeOpenedDocument, OfficePaintRequest, Rect } from "../../../../../../gateway/declarations/packages/experimental/client-ui-office-frame-forwarding/src/types.js";
interface Demand {
    view: FrameContentView;
    width: number;
    height: number;
    deviceScale: number;
    document: {
        width: number;
        height: number;
    };
    part: number;
    visible: boolean;
}
interface WindowPlan {
    window: FrameContentWindow;
    pixelWidth: number;
    pixelHeight: number;
    deviceScale: number;
    marginX: number;
    marginY: number;
}
interface RendererOwner {
    setView(view: FrameContentView): void;
    setWindow(window: FrameContentWindow): Promise<FrameForwardingViewport>;
    viewport(): FrameForwardingViewport | undefined;
    ready(): Promise<void>;
    paint(request: Omit<OfficePaintRequest, 'frame'>, generation: number): Promise<void>;
    retry(error: unknown): 'stale' | 'credit' | undefined;
    rebuild(): Promise<void>;
    waiting(waiting: boolean): void;
    failure(error: unknown): void;
}
export declare function renderWindow(demand: Demand, overscan: number): WindowPlan;
export declare class ViewportRenderer {
    private readonly settings;
    private readonly timeoutMs;
    private readonly owner;
    private demand;
    private requested;
    private displayed;
    private paintedGeneration;
    private dirty;
    private painted;
    private enabled;
    private stopped;
    private running;
    private settle;
    private retryTimer;
    private creditFailures;
    private presentationFailures;
    private presentationRetry;
    constructor(settings: OfficeOpenedDocument['rendering'], timeoutMs: number, owner: RendererOwner);
    update(demand: Demand): void;
    enable(enabled: boolean): void;
    viewportChanged(): void;
    content(window: Rect | undefined): void;
    presented(): void;
    presentationFailed(error: Error): void;
    invalidate(area?: Rect): void;
    private needsWindow;
    private active;
    private canPaint;
    private clearRetry;
    private needed;
    private kick;
    private paint;
    stop(): Promise<void>;
}
export {};
