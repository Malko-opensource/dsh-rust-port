import type { BrowserTarget } from "../browser/url.ts";
import type { BrowserPresentation } from "./BrowserPresentation.ts";
export declare const WEB_BROWSER_SANDBOX = "allow-scripts allow-forms allow-same-origin allow-popups allow-popups-to-escape-sandbox";
interface IframeDocument {
    readonly target: BrowserTarget;
    readonly revision: number;
    readonly sandboxed: boolean;
}
export interface IframePresentationEvents {
    readonly loaded: (revision: number) => void;
    readonly failed: (revision: number) => void;
    readonly remounted: () => void;
}
export declare class IframePresentation implements BrowserPresentation {
    private readonly events;
    private host;
    private element;
    private document;
    private rendered;
    constructor(events: IframePresentationEvents);
    mount(viewportId: string): () => void;
    show(value: IframeDocument): void;
    dispose(): void;
    private render;
}
export {};
