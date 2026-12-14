import type { ReactNode } from "../../../../../../../presentation-types.js";
import type { DockZone, FloatRect, PaneId, SplitId, TabId, TabRecord } from "./types.js";
export interface DockLabels {
    readonly emptyPane: string;
    readonly splitPane: string;
    readonly splitPaneShortcut?: string | undefined;
    readonly splitPaneKeys?: readonly string[] | undefined;
    readonly splitPaneDisabled: string;
    readonly splitPaneNarrow: string;
    readonly closeTab: string;
    readonly closeTabShortcut?: string | undefined;
    readonly closeTabKeys?: readonly string[] | undefined;
    readonly addTab: string;
    readonly dockFloat: string;
    readonly closeFloat: string;
    readonly dropZone: Readonly<Record<DockZone, string>>;
}
export type TabRenderer = (tab: TabRecord) => ReactNode;
export type TabMenuExtras = (tab: TabRecord, dismiss: () => void) => ReactNode;
export interface DockIntents {
    readonly focusTab: (tabId: TabId) => void;
    readonly focusPane: (paneId: PaneId) => void;
    readonly splitPane: (paneId: PaneId) => void;
    readonly addTab: (paneId: PaneId) => void;
    readonly closeTab: (tabId: TabId) => void;
    readonly duplicateTab: (tabId: TabId) => void;
    readonly floatTab: (tabId: TabId, rect?: FloatRect) => void;
    readonly unfloatPane: (paneId: PaneId) => void;
    readonly placeTab: (tabId: TabId, toPaneId: PaneId, index: number) => void;
    readonly dropTab: (tabId: TabId, paneId: PaneId, zone: DockZone) => void;
    readonly moveFloat: (paneId: PaneId, x: number, y: number) => void;
    readonly resizeFloat: (paneId: PaneId, rect: FloatRect) => void;
    readonly resizeSplit: (splitId: SplitId, sizes: readonly number[]) => void;
}
