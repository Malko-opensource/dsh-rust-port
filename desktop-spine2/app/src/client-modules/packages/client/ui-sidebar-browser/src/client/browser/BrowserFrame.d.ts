import type { HostObservable } from "../../../../../../../ported/packages/client/ui-slots/src/client/host-observable.js";
import type { BrowserTarget } from "../../../../../../../ported/packages/client/ui-sidebar-browser/src/client/browser/url.ts";
export interface BrowserLoadError {
    readonly code: number | undefined;
    readonly description: string | undefined;
}
export interface BrowserFrameState {
    readonly target: BrowserTarget | undefined;
    readonly address: 'empty' | 'requested' | 'observed' | 'unknown';
    readonly loading: boolean;
    readonly canGoBack: boolean;
    readonly canGoForward: boolean;
    readonly error: BrowserLoadError | undefined;
    readonly sandboxEnabled: boolean | undefined;
}
export interface BrowserSandboxControl {
    setEnabled(enabled: boolean): void;
}
export interface BrowserFrame extends HostObservable<BrowserFrameState> {
    readonly sandbox?: BrowserSandboxControl;
    loadUrl(target: BrowserTarget): void;
    goBack(): void;
    goForward(): void;
    reload(): void;
    dispose(): Promise<void>;
}
export declare function emptyBrowserFrame(): BrowserFrameState;
