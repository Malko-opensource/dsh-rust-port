/// <reference types="react" preserve="true" />
import type { EngineStoreHandle } from "../../../../../../ported/packages/client/store/src/client/index.ts";
import type { TabId } from "../../../../client/ui-dockkit/src/client/contract/types.js";
export interface PresentationAction {
    readonly disabled: boolean;
    readonly play: () => void;
}
type PresentationState = {
    byTab: Record<TabId, PresentationAction>;
};
type PresentationActions = {
    present: (state: PresentationState, tab: TabId, action: PresentationAction) => void;
    retire: (state: PresentationState, tab: TabId, play: PresentationAction['play']) => void;
};
export declare function createPresentationStore(): EngineStoreHandle<PresentationState, PresentationActions>;
export type PresentationStore = ReturnType<typeof createPresentationStore>;
export {};
