/// <reference types="react" preserve="true" />
import type { EngineStoreHandle } from "../../../../../../../ported/packages/client/store/src/client/index.ts";
import type { TabId } from "../../../../../../../client-modules/packages/client/ui-dockkit/src/client/contract/types.js";
import type { BrowserTabState } from "../../../../../../../ported/packages/client/ui-sidebar-browser/src/client/browser/BrowserPersistence.ts";
export interface BrowserState {
    byTab: Record<TabId, BrowserTabState>;
}
type BrowserActions = {
    replace: (draft: BrowserState, tabId: TabId, state: BrowserTabState) => void;
    forget: (draft: BrowserState, tabId: TabId) => void;
};
export declare function createBrowserStore(): EngineStoreHandle<BrowserState, BrowserActions>;
export type BrowserStore = ReturnType<typeof createBrowserStore>;
export {};
