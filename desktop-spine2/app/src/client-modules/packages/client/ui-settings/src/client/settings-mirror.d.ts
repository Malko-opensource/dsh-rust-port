import type { Context as ClientContext } from "../../../../../../gateway/declarations/vendor/cordis/src/index.js";
import type { SettingsNamespaceView } from "../../../../../../gateway/declarations/packages/api/remotes/src/client/index.js";
export interface SettingsDescribeView {
    namespaces: readonly SettingsNamespaceView[];
    writable: boolean;
    hasDocument: boolean;
}
export interface SettingsMirrorSnapshot {
    status: 'idle' | 'loading' | 'ready';
    view: SettingsDescribeView | undefined;
    error: string | null;
}
export interface SettingsDescribeFace {
    getSnapshot(): SettingsMirrorSnapshot;
    subscribe(listener: () => void): () => void;
    ensure(): Promise<void>;
    acceptView(view: SettingsNamespaceView): void;
}
export declare class SettingsDescribeMirror implements SettingsDescribeFace {
    private readonly ctx;
    private readonly store;
    private inFlight;
    private rerun;
    private generation;
    constructor(ctx: ClientContext);
    getSnapshot(): SettingsMirrorSnapshot;
    subscribe(listener: () => void): () => void;
    load(): Promise<void>;
    ensure(): Promise<void>;
    acceptView(view: SettingsNamespaceView): void;
    namespace(ns: string): SettingsNamespaceView | undefined;
    private run;
    private shouldRerun;
}
