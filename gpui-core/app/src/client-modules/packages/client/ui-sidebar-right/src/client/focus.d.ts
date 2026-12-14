/// <reference types="react" preserve="true" />
import type { LayoutState, PaneId, TabId } from "../../../ui-dockkit/src/client/contract/types.js";
import type { SessionId } from "../../../../../../gateway/declarations/packages/core/session/src/types.js";
import type { TabOccurrence } from "../../../../../../client-types/packages/client/ui-sidebar-right/src/client/tab-domain.js";
export interface SidebarRightTarget {
    readonly sessionId: SessionId;
    readonly paneId: PaneId;
    readonly host: 'dock' | 'float';
    readonly tabId: TabId | undefined;
    readonly occurrence: TabOccurrence | undefined;
    readonly navigationRevision: number | undefined;
}
export declare function sidebarTargetFromElement(element: Element | null, sessionId: SessionId, layout: LayoutState, occurrence: (tabId: TabId) => TabOccurrence): SidebarRightTarget | undefined;
export declare function visibleSidebarPane(document: Document, sessionId: SessionId, paneId: PaneId): HTMLElement | undefined;
export declare function observeSidebarFocus(document: Document): () => void;
