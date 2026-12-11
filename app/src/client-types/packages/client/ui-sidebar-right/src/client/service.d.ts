/// <reference types="react" preserve="true" />
import type {} from "../../../../../../gateway/declarations/vendor/cordis/src/events.js";
import { type SidebarRightTarget } from "../../../../../../client-modules/packages/client/ui-sidebar-right/src/client/focus.js";
import type { ObservableSnapshot } from "../../../../../../ported/packages/client/store/src/client/contract.ts";
import type { SnapshotStore } from "../../../../../../ported/packages/client/store/src/client/index.ts";
import type { FloatRect, PaneId, TabId, TabRecord } from "../../../../../../client-modules/packages/client/ui-dockkit/src/client/contract/types.js";
import type { BoundActions } from "../../../../../../ported/packages/client/store/src/client/contract.ts";
import type { SessionId } from "../../../../../../gateway/declarations/packages/core/session/src/types.js";
import type { SidebarRightResourceParams, SidebarRightTabParamsFor, SidebarRightTabParamsMap } from "../../../../../../ported/packages/client/ui-sidebar-right/src/client/contract/params.ts";
import type { SidebarRightDestination } from "../../../../../../client-modules/packages/client/ui-sidebar-right/src/client/contract/slots.js";
import type { SidebarRightTabRegistry } from "./tab-registry.js";
import { type SidebarRightState } from "./stores.js";
import type { createSidebarRightStore } from "./stores.js";
import { TabDomain, type PinResource } from "./tab-domain.js";
import { SidebarTabInventory } from "./tab-inventory.js";
export type SurfaceActions = BoundActions<ReturnType<typeof createSidebarRightStore>>;
export interface SidebarRightSurfaceStore {
    readonly actions: SurfaceActions;
    getSnapshot(): SidebarRightState;
    subscribe(listener: () => void): () => void;
}
interface Adoption {
    readonly store: SidebarRightSurfaceStore;
    readonly unsubscribe: () => void;
}
type RoomRule = (paneId: PaneId) => boolean;
interface SidebarRightSessions {
    readonly adopted: ReadonlyMap<SessionId, Adoption>;
    readonly rooms: ReadonlyMap<SessionId, RoomRule>;
    readonly onScreen: ObservableSnapshot<SessionId | undefined>;
    readonly openTabs: SidebarTabInventory['source'];
    readonly flashes: Map<SessionId, SnapshotStore<SidebarRightFlash | undefined>>;
}
export declare function createSidebarRightController(tabs: SidebarRightTabRegistry, pin: PinResource, host: SidebarRightHost): {
    controller: SidebarRightController;
    adopt: (sessionId: SessionId, store: SidebarRightSurfaceStore) => () => void;
    forget: (sessionId: SessionId) => void;
    show: (sessionId: SessionId | undefined) => void;
    measure: (sessionId: SessionId, canSplitPane: RoomRule) => void;
};
export interface SidebarRightHost {
    readonly autoFullscreen: () => boolean;
    readonly openWithFocus: (sessionId: SessionId, open: () => PaneId | undefined) => void;
    readonly closeWithFocus: (sessionId: SessionId, paneId: PaneId, close: () => void) => void;
}
export interface SidebarRightPlacement {
    readonly paneId?: PaneId;
    readonly preferNewPane?: boolean;
    readonly replaceTab?: TabId;
    readonly revealIfOpened?: boolean;
}
export interface SidebarRightOpenResourceOptions extends SidebarRightPlacement {
    readonly kind?: string;
    readonly params?: SidebarRightResourceParams;
    readonly destination?: SidebarRightDestination;
}
export interface SidebarRightOpenContentOptions {
    readonly key?: string;
    readonly destination?: SidebarRightDestination;
}
export interface SidebarRightOpenTabOptions<K extends string = string> extends SidebarRightPlacement {
    readonly params?: SidebarRightTabParamsFor<K>;
}
export interface SidebarRightFlash {
    readonly paneId: PaneId;
    readonly serial: number;
}
export type SidebarRightCloseHandler = (sessionId: SessionId, tab: TabRecord) => void;
export interface ISidebarRight {
    readonly mounted: ObservableSnapshot<SessionId | undefined>;
    openResource(address: string, options?: SidebarRightOpenResourceOptions): void;
    openContent<K extends Extract<keyof SidebarRightTabParamsMap, string>>(kind: K, content: SidebarRightTabParamsMap[K], options?: SidebarRightOpenContentOptions): void;
    openTab<K extends string>(kind: K, options?: SidebarRightOpenTabOptions<K>): void;
    close(tabId: TabId): void;
    hide(tabId: TabId): void;
    active(): TabRecord | undefined;
    isExpanded(): boolean;
    toggleExpanded(): void;
    focus(tabId: TabId): void;
    split(paneId?: PaneId): PaneId | undefined;
    float(tabId: TabId, rect?: FloatRect): void;
    dock(paneId: PaneId): void;
}
export declare class SidebarRightController implements ISidebarRight {
    private readonly tabs;
    private readonly host;
    readonly openTabs: SidebarTabInventory['source'];
    readonly mounted: ObservableSnapshot<SessionId | undefined>;
    private readonly adopted;
    private readonly rooms;
    private readonly closeHandlers;
    private readonly flashes;
    registerCloseHandler(kind: string, handler: SidebarRightCloseHandler): () => void;
    readonly tabDomain: TabDomain;
    constructor(tabs: SidebarRightTabRegistry, pin: PinResource, host: SidebarRightHost, sessions: SidebarRightSessions);
    menuTabs(sessionId: SessionId, paneId: PaneId, tabId: TabId): {
        all: readonly TabId[];
        right: readonly TabId[];
        close: boolean;
    };
    tabsIn(sessionId: SessionId): readonly TabRecord[];
    openResource(address: string, options?: SidebarRightOpenResourceOptions): void;
    openContent<K extends Extract<keyof SidebarRightTabParamsMap, string>>(kind: K, content: SidebarRightTabParamsMap[K], options?: SidebarRightOpenContentOptions): void;
    openTab<K extends string>(kind: K, options?: SidebarRightOpenTabOptions<K>): void;
    openResourceIn(sessionId: SessionId, address: string, options?: SidebarRightOpenResourceOptions): void;
    openTabIn<K extends string>(sessionId: SessionId, kind: K, options?: SidebarRightOpenTabOptions<K>): void;
    closeIn(sessionId: SessionId, tabId: TabId): void;
    private removeAfterCleanup;
    private placeResource;
    private placeIn;
    private placeTab;
    private place;
    flashOf(sessionId: SessionId): ObservableSnapshot<SidebarRightFlash | undefined>;
    private flashSource;
    private flashShowing;
    private flash;
    close(tabId: TabId): void;
    hide(tabId: TabId): void;
    active(): TabRecord | undefined;
    isExpanded(): boolean;
    toggleExpanded(): void;
    focus(tabId: TabId): void;
    focusedTarget(element?: Element | null): SidebarRightTarget | undefined;
    commandTarget(element?: Element | null): SidebarRightTarget | undefined;
    openTabFromTarget(kind: string, target: SidebarRightTarget): void;
    canCloseTarget(target: SidebarRightTarget): boolean;
    closeTarget(target: SidebarRightTarget): 'closed' | 'unavailable' | 'stale';
    isTargetCurrent(target: SidebarRightTarget): boolean;
    splitBlock(target: SidebarRightTarget): 'stale' | 'collapsed' | 'float' | 'empty' | 'budget' | 'width' | undefined;
    toggleFullscreen(target: SidebarRightTarget): void;
    split(paneId?: PaneId): PaneId | undefined;
    float(tabId: TabId, rect?: FloatRect): void;
    dock(paneId: PaneId): void;
    _undo(): void;
    _redo(): void;
    private screen;
    private mountedSurface;
    private canSplitPane;
    private actionsFor;
    private require;
}
export {};
