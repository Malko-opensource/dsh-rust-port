import type { BrowserPresentation } from "../../../../../../../ported/packages/client/ui-sidebar-browser/src/client/view/BrowserPresentation.ts";
import type { BrowserFrame } from "../../../../../../../client-modules/packages/client/ui-sidebar-browser/src/client/browser/BrowserFrame.js";
import type { BrowserTabState } from "../../../../../../../ported/packages/client/ui-sidebar-browser/src/client/browser/BrowserPersistence.ts";
export interface BrowserPageOptions {
    readonly initial: BrowserTabState | undefined;
    readonly persist: (state: BrowserTabState) => void;
    readonly openRequested: (url: string) => void;
}
export interface BrowserPage {
    readonly frame: BrowserFrame;
    readonly presentation: BrowserPresentation;
}
export type BrowserPageFactory = (options: BrowserPageOptions) => BrowserPage;
