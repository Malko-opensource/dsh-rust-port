/// <reference types="react" preserve="true" />
import type { BoundActions } from "../../../../../../../ported/packages/client/store/src/client/contract.ts";
import type { TabId } from "../../../../../../../client-modules/packages/client/ui-dockkit/src/client/contract/types.js";
import type { HostObservable } from "../../../../../../../client-modules/packages/client/ui-slots/src/client/renderer.js";
import type { BrowserFrameState } from "../../../../../../../client-modules/packages/client/ui-sidebar-browser/src/client/browser/BrowserFrame.js";
import type { BrowserPageFactory } from "./BrowserPage.js";
import { type BrowserTabState } from "../../../../../../../ported/packages/client/ui-sidebar-browser/src/client/browser/BrowserPersistence.ts";
import type { BrowserStore } from "./store.js";
import { type BrowserAddressFailure, type BrowserTarget } from "../../../../../../../ported/packages/client/ui-sidebar-browser/src/client/browser/url.ts";
export interface BrowserControllerState {
    readonly frame: BrowserFrameState;
    readonly restoreTarget: BrowserTarget | undefined;
    readonly addressFailure: BrowserAddressFailure | undefined;
    readonly addressRevision: number;
}
export interface BrowserControllerOptions {
    readonly tabId: TabId;
    readonly signal: AbortSignal;
    readonly applicationOrigin: string;
    readonly initial: BrowserTabState | undefined;
    readonly actions: BoundActions<BrowserStore>;
    readonly createPage: BrowserPageFactory;
    readonly openTab: (url: string) => void;
}
export declare class BrowserController implements HostObservable<BrowserControllerState> {
    private readonly options;
    private readonly page;
    private readonly store;
    private readonly unsubscribe;
    private actions;
    private checkpoint;
    private started;
    private disposed;
    private disposal;
    private readonly abort;
    constructor(options: BrowserControllerOptions);
    getSnapshot: () => BrowserControllerState;
    subscribe: (listener: () => void) => (() => void);
    mount(viewportId: string): () => void;
    start(initialUrl: string | undefined): void;
    restore(): void;
    loadUrl(value: string): void;
    goBack(): void;
    goForward(): void;
    reload(): void;
    setSandbox(enabled: boolean): void;
    rebind(actions: BoundActions<BrowserStore>): void;
    dispose(): Promise<void>;
    private publishSaved;
    private addressFailed;
    private command;
}
export interface BrowserMountRequest {
    readonly tabId: TabId;
    readonly signal: AbortSignal;
    readonly viewportId: string;
    readonly applicationOrigin: string;
    readonly initial: BrowserTabState | undefined;
    readonly initialUrl: string | undefined;
    readonly openTab: (url: string) => void;
}
export interface BrowserInjected {
    readonly keyedHooks: {
        readonly browserState: (key: string) => HostObservable<BrowserControllerState> | undefined;
    };
    mount(request: BrowserMountRequest): () => void;
    dispose(): Promise<void>;
    rebind(actions: BoundActions<BrowserStore>): void;
    loadUrl(tabId: TabId, value: string): void;
    restore(tabId: TabId): void;
    goBack(tabId: TabId): void;
    goForward(tabId: TabId): void;
    reload(tabId: TabId): void;
    setSandbox(tabId: TabId, enabled: boolean): void;
}
export declare function createBrowserControllers(actions: BoundActions<BrowserStore>, createPage: BrowserPageFactory, isTabOpen: (tabId: TabId) => boolean): BrowserInjected;
