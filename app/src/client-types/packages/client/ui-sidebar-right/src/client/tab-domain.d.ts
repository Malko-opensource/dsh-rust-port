/// <reference types="react" preserve="true" />
import type { Branded } from "../../../../util/brand/src/index.js";
import type { LayoutState, TabId, TabRecord } from "../../../../../../client-modules/packages/client/ui-dockkit/src/client/contract/types.js";
import type { SnapshotStore } from "../../../../../../ported/packages/client/store/src/client/index.ts";
import type { SessionId } from "../../../../../../gateway/declarations/packages/core/session/src/types.js";
import type { SidebarRightNavigationParams } from "../../../../../../ported/packages/client/ui-sidebar-right/src/client/contract/params.ts";
import type { SidebarRightTabActions, SidebarRightTabCommands, SidebarRightTabNavigation } from "../../../../../../client-modules/packages/client/ui-sidebar-right/src/client/contract/slots.js";
import type { SidebarRightOpenResourceOptions, SidebarRightOpenTabOptions } from "./service.js";
export interface SidebarRightNavigator {
    openResourceIn(sessionId: SessionId, address: string, options?: SidebarRightOpenResourceOptions): void;
    openTabIn(sessionId: SessionId, kind: string, options?: SidebarRightOpenTabOptions): void;
    closeIn(sessionId: SessionId, tabId: TabId): void;
}
export type PinResource = (address: string, signal: AbortSignal) => void;
export type SidebarRightOccurrenceId = Branded<'SidebarRightOccurrenceId'>;
export interface TabOccurrence {
    readonly commands: SidebarRightTabCommands;
    readonly id: SidebarRightOccurrenceId;
    readonly sessionId: SessionId;
    readonly tabId: TabId;
    readonly signal: AbortSignal;
    readonly navigation: SnapshotStore<SidebarRightTabNavigation>;
    readonly tabActions: SidebarRightTabActions;
}
export declare class TabDomain {
    private readonly navigator;
    private readonly pin;
    private readonly bySession;
    constructor(navigator: SidebarRightNavigator, pin: PinResource);
    sync(sessionId: SessionId, layout: LayoutState): void;
    occurrence(sessionId: SessionId, tab: Pick<TabRecord, 'id'>): TabOccurrence;
    navigate(sessionId: SessionId, tabId: TabId, target: {
        address: string;
        params: SidebarRightNavigationParams;
    }): void;
    dispose(): void;
    private session;
    private hold;
}
