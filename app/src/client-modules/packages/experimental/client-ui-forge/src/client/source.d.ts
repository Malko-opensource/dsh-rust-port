import type { HostObservable } from "../../../../client/ui-slots/src/client/index.js";
import type { ForgeChangeRequestListState, ForgeChangeRequestStatesFrame, ForgePanelState } from "../../../../../../gateway/declarations/packages/experimental/client-ui-forge/src/types.js";
import type { ForgePanelKey } from "./locales.js";
export interface StreamSnapshot<S> {
    readonly state: S;
    readonly disconnected: boolean;
}
export type PanelSnapshot = StreamSnapshot<ForgePanelState | null>;
export interface HostStream<F> extends AsyncIterable<F> {
    dispose: () => void;
}
export type PanelStream = HostStream<ForgePanelState>;
export interface PageVisibility {
    readonly hidden: () => boolean;
    readonly subscribe: (listener: () => void) => () => void;
}
export declare const HIDDEN_GRACE_MS = 30000;
export declare const pageVisibility: PageVisibility;
export interface StreamSourceDeps<F> {
    readonly open: (signal: AbortSignal) => HostStream<F>;
    readonly subscribeReset: (listener: () => void) => () => void;
    readonly visibility?: PageVisibility;
}
export type PanelSourceDeps = StreamSourceDeps<ForgePanelState>;
export interface StreamSource<S> {
    readonly observable: HostObservable<StreamSnapshot<S>>;
    readonly reconnect: () => void;
    readonly close: () => void;
}
export interface PanelSource {
    readonly hooks: {
        readonly panel: HostObservable<PanelSnapshot>;
    };
    readonly reconnect: () => void;
    readonly close: () => void;
}
export declare function createStreamSource<F, S>(deps: StreamSourceDeps<F>, initial: S, fold: (state: S, frame: F) => S): StreamSource<S>;
export declare function createPanelSource(deps: PanelSourceDeps): PanelSource;
export declare function foldStates(states: ReadonlyMap<string, ForgeChangeRequestListState>, frame: ForgeChangeRequestStatesFrame): ReadonlyMap<string, ForgeChangeRequestListState>;
export interface ActionNotice {
    readonly key: ForgePanelKey;
    readonly params: Readonly<Record<string, string | number>>;
    readonly tone: 'success' | 'failure';
    readonly undo: (() => void) | undefined;
    readonly seq: number;
}
export interface NoticeOptions {
    readonly params?: Readonly<Record<string, string | number>>;
    readonly tone?: ActionNotice['tone'];
    readonly undo?: () => void;
}
export interface NoticeSource {
    readonly hooks: {
        readonly notice: HostObservable<ActionNotice | null>;
    };
    readonly report: (key: ForgePanelKey, options?: NoticeOptions) => void;
    readonly dismiss: () => void;
}
export declare function createNoticeSource(): NoticeSource;
