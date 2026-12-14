import type { Branded } from "../../../../../../../client-types/packages/util/brand/src/index.js";
export type PaneId = Branded<'PaneId'>;
export type SplitId = Branded<'SplitId'>;
export type NodeId = PaneId | SplitId;
export type TabId = Branded<'TabId'>;
export type SplitAxis = 'row' | 'column';
export type SplitDirection = 'before' | 'after';
export type DockZone = 'center' | 'top' | 'right' | 'bottom' | 'left';
export type DockMode = 'push' | 'fullscreen';
export interface FloatRect {
    readonly x: number;
    readonly y: number;
    readonly width: number;
    readonly height: number;
}
export interface SplitNode {
    readonly kind: 'split';
    readonly id: SplitId;
    readonly axis: SplitAxis;
    readonly children: readonly NodeId[];
    readonly sizes: readonly number[];
}
export type PaneHost = 'dock' | 'float';
export interface PaneNode {
    readonly kind: 'pane';
    readonly id: PaneId;
    readonly host: PaneHost;
    readonly tabs: readonly TabId[];
    readonly activeTabId: TabId | undefined;
    readonly rect: FloatRect | undefined;
}
export type LayoutNode = SplitNode | PaneNode;
export interface TabRecord {
    readonly id: TabId;
    readonly kind: string;
    readonly contentId: string;
    readonly title: string;
}
export interface LayoutState {
    readonly nodes: Readonly<Record<NodeId, LayoutNode>>;
    readonly tabs: Readonly<Record<TabId, TabRecord>>;
    readonly rootId: NodeId;
    readonly floats: readonly PaneId[];
    readonly activePaneId: PaneId;
    readonly expanded: boolean;
    readonly mode: DockMode;
}
export type PaneAttachment = {
    readonly mode: 'child';
    readonly parentId: SplitId;
    readonly index: number;
    readonly sizes: readonly number[];
} | {
    readonly mode: 'wrap';
    readonly targetId: NodeId;
    readonly split: SplitNode;
} | {
    readonly mode: 'float';
    readonly index: number;
};
export type LayoutOp = {
    readonly type: 'split';
    readonly paneId: PaneId;
    readonly axis: SplitAxis;
    readonly direction: SplitDirection;
    readonly newPaneId: PaneId;
    readonly newSplitId: SplitId;
} | {
    readonly type: 'merge';
    readonly paneId: PaneId;
} | {
    readonly type: 'openTab';
    readonly paneId: PaneId;
    readonly tab: TabRecord;
    readonly index: number;
} | {
    readonly type: 'closeTab';
    readonly tabId: TabId;
} | {
    readonly type: 'moveTab';
    readonly tabId: TabId;
    readonly toPaneId: PaneId;
    readonly index: number;
} | {
    readonly type: 'reorderTab';
    readonly tabId: TabId;
    readonly index: number;
} | {
    readonly type: 'focusTab';
    readonly tabId: TabId;
} | {
    readonly type: 'focusPane';
    readonly paneId: PaneId;
} | {
    readonly type: 'resize';
    readonly splitId: SplitId;
    readonly sizes: readonly number[];
} | {
    readonly type: 'float';
    readonly tabId: TabId;
    readonly newPaneId: PaneId;
    readonly rect: FloatRect;
} | {
    readonly type: 'unfloat';
    readonly paneId: PaneId;
    readonly toPaneId: PaneId;
    readonly index: number;
} | {
    readonly type: 'moveFloat';
    readonly paneId: PaneId;
    readonly x: number;
    readonly y: number;
} | {
    readonly type: 'resizeFloat';
    readonly paneId: PaneId;
    readonly rect: FloatRect;
} | {
    readonly type: 'setExpanded';
    readonly expanded: boolean;
} | {
    readonly type: 'setMode';
    readonly mode: DockMode;
} | {
    readonly type: 'insertPane';
    readonly pane: PaneNode;
    readonly tabs: readonly TabRecord[];
    readonly attach: PaneAttachment;
} | {
    readonly type: 'insertTab';
    readonly paneId: PaneId;
    readonly tab: TabRecord;
    readonly index: number;
} | {
    readonly type: 'restoreFocus';
    readonly activePaneId: PaneId;
    readonly floats: readonly PaneId[];
    readonly paneActiveTabs: Readonly<Record<PaneId, TabId | undefined>>;
};
export type FocusOpType = 'focusTab' | 'focusPane' | 'restoreFocus';
export interface ApplyResult {
    readonly state: LayoutState;
    readonly inverse: readonly LayoutOp[];
}
