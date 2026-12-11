/// <reference types="react" preserve="true" />
import type { EngineStoreHandle } from "../../../../../../ported/packages/client/store/src/client/index.ts";
import type { DockMode, DockZone, FloatRect, LayoutState, PaneId, SplitId, TabId } from "../../../../../../client-modules/packages/client/ui-dockkit/src/client/contract/types.js";
import type { History } from "../../../ui-dockkit/src/client/engine/sequence.js";
import { type SidebarRightSeed } from "../../../../../../client-modules/packages/client/ui-sidebar-right/src/client/contract/seed.js";
import type { SidebarRightDestination } from "../../../../../../client-modules/packages/client/ui-sidebar-right/src/client/contract/slots.js";
export interface SurfaceState {
    readonly layout: LayoutState;
    readonly history: History;
    readonly minted: number;
}
export interface SidebarRightState {
    bySession: Record<string, SurfaceState>;
}
export declare function canCloseTab(surface: SurfaceState, tabId: TabId): boolean;
export interface OpenContentIntent {
    readonly kind: string;
    readonly contentId: string;
    readonly title: string;
    readonly paneId?: PaneId;
    readonly preferNewPane?: boolean;
    readonly replaceTab?: TabId;
    readonly revealIfOpened?: boolean;
    readonly destination?: SidebarRightDestination;
}
export declare function findHostContentTab(state: LayoutState, destination: SidebarRightDestination, contentId: string, kind: string): TabId | undefined;
export declare function createSurface(): SurfaceState;
export declare function soleDockedTab(state: LayoutState, tabId: TabId): boolean;
type SidebarRightActions = {
    open: (draft: SidebarRightState, sessionId: string) => void;
    setExpanded: (draft: SidebarRightState, sessionId: string, expanded: boolean) => void;
    toggleExpanded: (draft: SidebarRightState, sessionId: string) => void;
    setMode: (draft: SidebarRightState, sessionId: string, mode: DockMode) => void;
    splitPane: (draft: SidebarRightState, sessionId: string, paneId?: PaneId, settled?: (paneId: PaneId) => void) => void;
    openContent: (draft: SidebarRightState, sessionId: string, intent: OpenContentIntent, settled: (tabId: TabId) => void) => void;
    duplicateTab: (draft: SidebarRightState, sessionId: string, tabId: TabId) => void;
    closeTab: (draft: SidebarRightState, sessionId: string, tabId: TabId) => void;
    focusTab: (draft: SidebarRightState, sessionId: string, tabId: TabId) => void;
    focusPane: (draft: SidebarRightState, sessionId: string, paneId: PaneId) => void;
    placeTab: (draft: SidebarRightState, sessionId: string, tabId: TabId, toPaneId: PaneId, index: number) => void;
    dropTab: (draft: SidebarRightState, sessionId: string, tabId: TabId, paneId: PaneId, zone: DockZone) => void;
    floatTab: (draft: SidebarRightState, sessionId: string, tabId: TabId, rect?: FloatRect) => void;
    unfloatPane: (draft: SidebarRightState, sessionId: string, paneId: PaneId) => void;
    moveFloat: (draft: SidebarRightState, sessionId: string, paneId: PaneId, x: number, y: number) => void;
    resizeFloat: (draft: SidebarRightState, sessionId: string, paneId: PaneId, rect: FloatRect) => void;
    resizeSplit: (draft: SidebarRightState, sessionId: string, splitId: SplitId, sizes: readonly number[]) => void;
    undo: (draft: SidebarRightState, sessionId: string) => void;
    redo: (draft: SidebarRightState, sessionId: string) => void;
};
export declare function createSidebarRightStore(seed: () => SidebarRightSeed): EngineStoreHandle<SidebarRightState, SidebarRightActions>;
export {};
