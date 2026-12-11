import type { FrameForwardingViewport } from "../../../../../../client-types/packages/experimental/frame-forwarding/src/types.js";
import type { FrameContentWindow, FrameForwardingFrame, FrameRxEvent } from "./api.js";
import type { ContentState } from "./content.js";
interface MountOwner {
    content(): ContentState | undefined;
    viewport(value: Omit<FrameForwardingViewport, 'version'>, completion: Promise<FrameForwardingViewport>): Promise<FrameForwardingViewport>;
    report(event: FrameRxEvent): void;
    failure(error: Error): void;
}
export interface ElementMount {
    readonly submittedWindow: FrameContentWindow | undefined;
    present(frame: FrameForwardingFrame): void | Promise<void>;
    dirty(): void;
    setVisible(visible: boolean): void;
    pushContent(): void;
    requestViewport(): Promise<FrameForwardingViewport>;
    dispose(reason?: Error): void;
}
export declare function mountElement(element: HTMLElement, owner: MountOwner, initialVisible?: boolean): ElementMount;
export {};
