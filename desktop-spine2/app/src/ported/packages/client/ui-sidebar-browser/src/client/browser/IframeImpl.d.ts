import type { IframePresentation } from "../view/IframePresentation.js";
import { type BrowserFrame, type BrowserFrameState, type BrowserSandboxControl } from "../../../../../../../client-modules/packages/client/ui-sidebar-browser/src/client/browser/BrowserFrame.js";
import type { BrowserPageOptions } from "./BrowserPage.ts";
import type { BrowserTarget } from "./url.ts";
export declare class IframeImpl implements BrowserFrame {
    private readonly options;
    private readonly presentation;
    readonly sandbox: BrowserSandboxControl;
    private readonly navigation;
    private readonly store;
    private sandboxed;
    private error;
    private disposed;
    private disposal;
    constructor(options: BrowserPageOptions, presentation: IframePresentation);
    handleLoaded(revision: number): void;
    handleLoadFailed(revision: number): void;
    getSnapshot: () => BrowserFrameState;
    subscribe: (listener: () => void) => (() => void);
    loadUrl(target: BrowserTarget): void;
    goBack(): void;
    goForward(): void;
    reload(): void;
    dispose(): Promise<void>;
    private setSandbox;
    private load;
    private snapshot;
    private publish;
}
