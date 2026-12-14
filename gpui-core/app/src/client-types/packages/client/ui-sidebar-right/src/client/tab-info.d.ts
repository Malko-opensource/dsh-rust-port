/// <reference types="react" preserve="true" />
import type { ShortcutCatalogEntry } from "../../../shortcuts/src/client/index.js";
import type { TabId } from "../../../../../../client-modules/packages/client/ui-dockkit/src/client/contract/types.js";
import type { KeyedSnapshotSelectorHook, PropsStore, SlotHookFactory } from "../../../../../../client-modules/packages/client/ui-slots/src/client/index.js";
import type { SidebarRightTabActions, SidebarRightTabNavigation, UseSidebarRightTabInfo } from "../../../../../../client-modules/packages/client/ui-sidebar-right/src/client/contract/slots.js";
import type { createSidebarRightStore } from "./stores.js";
export interface TabHookContext {
    readonly shortcuts: readonly ShortcutCatalogEntry[];
    readonly tabId: TabId;
    readonly title: boolean;
    readonly fullscreen: boolean;
    readonly active: boolean;
    readonly signal: AbortSignal;
    readonly actions: SidebarRightTabActions;
    readonly useStore: PropsStore<ReturnType<typeof createSidebarRightStore>>['useStore'];
    readonly useTabNavigation: KeyedSnapshotSelectorHook<SidebarRightTabNavigation>;
}
export declare const tabInfoFactory: SlotHookFactory<'sidebar.right.pane.tab', UseSidebarRightTabInfo>;
export declare const guideTabInfoFactory: (_standard: unknown, useTabInfo: UseSidebarRightTabInfo) => UseSidebarRightTabInfo;
