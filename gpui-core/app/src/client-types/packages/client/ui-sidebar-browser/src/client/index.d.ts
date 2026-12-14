import type {} from "../../../locale/src/client/index.js";
import type {} from "../../../ui-renderer/src/client/index.js";
import type {} from "../../../ui-session/src/client/index.js";
import type {} from "../../../ui-sidebar-right/src/client/index.js";
import type {} from "../../../../api/workspace-controller/src/client/index.js";
import type { Context } from "../../../../../../gateway/declarations/vendor/cordis/src/context.js";
export type { BrowserBodyProps } from "../../../../../../client-type-fragments/packages/client/ui-sidebar-browser/src/client/view/BrowserBody.js";
export type { BrowserControllerState, BrowserInjected, BrowserMountRequest } from "./browser/BrowserController.js";
export type { BrowserFrame, BrowserFrameState, BrowserLoadError, BrowserSandboxControl } from "../../../../../../client-modules/packages/client/ui-sidebar-browser/src/client/browser/BrowserFrame.js";
export type { BrowserPage, BrowserPageFactory, BrowserPageOptions } from "./browser/BrowserPage.js";
export type { BrowserPresentation } from "../../../../../../ported/packages/client/ui-sidebar-browser/src/client/view/BrowserPresentation.ts";
export type { BrowserFailure, BrowserHistoryEntry, BrowserNavigationStatus, BrowserTabState } from "../../../../../../ported/packages/client/ui-sidebar-browser/src/client/browser/BrowserPersistence.ts";
export type { SidebarBrowserKey } from "./locales.js";
export type { BrowserState } from "./browser/store.js";
export type { BrowserAddressFailure, BrowserAddressResult, BrowserTarget } from "../../../../../../ported/packages/client/ui-sidebar-browser/src/client/browser/url.ts";
declare module "../../../ui-sidebar-right/src/client/index.js" {
    interface SidebarRightTabParamsMap {
        browser: {
            readonly url?: string;
        };
    }
}
export declare const inject: string[];
export declare function apply(ctx: Context): void;
