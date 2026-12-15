import type { DockMode, DockZone, FloatRect, LayoutOp, LayoutState, PaneId, SplitId, TabId } from "../../../../../../../client-modules/packages/client/ui-dockkit/src/client/contract/types.js";
import type { TabFactory } from "../../../../../../../client-modules/packages/client/ui-dockkit/src/client/engine/initial.js";
export interface Mint {
    (prefix: 'tab'): TabId;
    (prefix: 'pane' | 'float'): PaneId;
    (prefix: 'split'): SplitId;
}
export interface OpenContentInput {
    readonly contentId: string;
    readonly title: string;
    readonly kind: string;
    readonly paneId?: PaneId;
    readonly index?: number;
    readonly revealIfOpened?: boolean;
}
export interface PlannedTab {
    readonly ops: readonly LayoutOp[];
    readonly tabId: TabId;
}
export declare function findPaneContentTab(state: LayoutState, paneId: PaneId, contentId: string, kind?: string): TabId | undefined;
export declare function findContentTab(state: LayoutState, contentId: string, kind?: string): TabId | undefined;
export declare function activeDockPaneId(state: LayoutState): PaneId;
export declare function planSetExpanded(state: LayoutState, expanded: boolean): readonly LayoutOp[];
export declare function planSetMode(state: LayoutState, mode: DockMode): readonly LayoutOp[];
export declare function planSplitPane(state: LayoutState, mint: Mint, paneId?: PaneId, makePaneTab?: TabFactory): readonly LayoutOp[];
export declare function planAddTab(state: LayoutState, mint: Mint, paneId: PaneId, makeTab?: TabFactory): readonly LayoutOp[];
export declare function planOpenContent(state: LayoutState, mint: Mint, input: OpenContentInput): PlannedTab;
export declare function planDuplicateTab(state: LayoutState, mint: Mint, tabId: TabId): PlannedTab;
export declare function planPlaceTab(state: LayoutState, tabId: TabId, toPaneId: PaneId, index: number): readonly LayoutOp[];
export declare function planDropTab(state: LayoutState, mint: Mint, tabId: TabId, targetPaneId: PaneId, zone: DockZone, makeTab?: TabFactory): readonly LayoutOp[];
export declare function planFloatTab(state: LayoutState, mint: Mint, tabId: TabId, rect?: FloatRect): {
    readonly ops: readonly LayoutOp[];
    readonly paneId: PaneId;
};
export declare function planUnfloatPane(state: LayoutState, paneId: PaneId, toPaneId?: PaneId): readonly LayoutOp[];
export declare function planResizeSplit(splitId: SplitId, sizes: readonly number[], minimum?: number): readonly LayoutOp[];
export declare function planSettle(state: LayoutState, mint: Mint, makeTab?: TabFactory): readonly LayoutOp[];
