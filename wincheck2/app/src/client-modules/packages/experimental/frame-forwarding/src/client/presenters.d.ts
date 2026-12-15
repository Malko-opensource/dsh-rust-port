import type { FrameContentWindow, FrameForwardingFrame } from "./api.js";
import type { ContentState } from "./content.js";
export interface MediaPresenter {
    readonly submittedWindow: FrameContentWindow | undefined;
    present(frame: FrameForwardingFrame): void | Promise<void>;
    resume(): void;
    setContent(content: ContentState | undefined): void;
    dispose(): void;
}
export declare function createMediaPresenter(element: HTMLElement, failure: (error: Error) => void, submitted: (generation: number) => void): MediaPresenter;
