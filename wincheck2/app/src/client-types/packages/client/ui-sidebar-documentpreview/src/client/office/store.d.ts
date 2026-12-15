/// <reference types="react" preserve="true" />
import type { EngineStoreHandle } from "../../../../../../../ported/packages/client/store/src/client/index.ts";
import type { TabId } from "../../../../../../../client-modules/packages/client/ui-dockkit/src/client/contract/types.js";
import type { OfficeFileBytes } from "./cache.js";
import type { DocumentFileBytes } from "../../../../../../../client-modules/packages/client/ui-sidebar-documentpreview/src/client/rpc.js";
export interface OfficeView {
    readonly revision: number;
    readonly file?: OfficeFileBytes | DocumentFileBytes;
    readonly failure?: {
        readonly code: string;
        readonly message: string;
    };
}
export interface OfficeState {
    byTab: Record<TabId, OfficeView>;
    nativeUnavailable: Record<TabId, number>;
}
type OfficeActions = {
    loading: (state: OfficeState, tab: TabId, revision: number) => void;
    complete: (state: OfficeState, tab: TabId, revision: number, file: OfficeFileBytes | DocumentFileBytes) => void;
    failed: (state: OfficeState, tab: TabId, revision: number, failure: NonNullable<OfficeView['failure']>) => void;
    nativeUnavailable: (state: OfficeState, tab: TabId, revision: number) => void;
    forget: (state: OfficeState, tab: TabId) => void;
};
export declare function createOfficeStore(): EngineStoreHandle<OfficeState, OfficeActions>;
export type OfficeStore = ReturnType<typeof createOfficeStore>;
export {};
