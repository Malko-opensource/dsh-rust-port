/// <reference types="react" preserve="true" />
import type { EngineStoreHandle } from "../../../../../../ported/packages/client/store/src/client/index.ts";
import type { TabId } from "../../../ui-dockkit/src/client/contract/types.js";
export interface ReviewTabState {
    index: number;
    split: boolean;
    wrap: boolean;
    navigated: number;
}
export interface ReviewState {
    byTab: Record<TabId, ReviewTabState>;
}
type ReviewActions = {
    navigated: (draft: ReviewState, tabId: TabId, revision: number, index: number) => void;
    selected: (draft: ReviewState, tabId: TabId, index: number) => void;
    toggledSplit: (draft: ReviewState, tabId: TabId) => void;
    toggledWrap: (draft: ReviewState, tabId: TabId) => void;
    forget: (draft: ReviewState, tabId: TabId) => void;
};
export declare function createReviewStore(): EngineStoreHandle<ReviewState, ReviewActions>;
export {};
