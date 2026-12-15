/// <reference types="react" preserve="true" />
import type {} from "../../../../../../../client-types/packages/client/locale/src/client/index.js";
import type { ShortcutCatalogEntry } from "../../../../../../../client-types/packages/client/shortcuts/src/client/index.js";
import type { RightbarOwnerProps } from "../../../../../../../client-types/packages/client/ui-layout/src/client/index.js";
import type { PaneId, TabId, TabRecord } from "../../../../ui-dockkit/src/client/contract/types.js";
import type { SlotHookFactory } from "../../../../ui-slots/src/client/index.js";
import type { TabHookContext } from "../../../../../../../client-types/packages/client/ui-sidebar-right/src/client/tab-info.js";
import type { SidebarRightKey } from "../../../../../../../ported/packages/client/ui-sidebar-right/src/client/locales.ts";
import type { SidebarRightNavigationParams, SidebarRightResourceParams, SidebarRightTabParamsFor } from "../../../../../../../ported/packages/client/ui-sidebar-right/src/client/contract/params.ts";
declare module "../../../../ui-slots/src/client/index.js" {
    interface LocaleNamespaceMap {
        sidebarRight: SidebarRightKey;
    }
    interface SlotMap {
        'rightbar.session': {
            kind: 'single';
            scope: 'session';
            owner: RightbarOwnerProps & {
                readonly active: boolean;
                readonly retainTab: (tabId: TabId, signal: AbortSignal) => () => void;
            };
        };
        'sidebar.right.pane.tab': {
            kind: 'keyed';
            scope: 'session';
            hookContext: TabHookContext;
            inject: SidebarRightTabInjected;
        };
        'sidebar.right.pane.tab.title': {
            kind: 'keyed';
            scope: 'session';
            hookContext: TabHookContext;
            inject: SidebarRightTabInjected;
        };
        'sidebar.right.tab.guide': {
            kind: 'chain';
            scope: 'session';
            hookContext: UseSidebarRightTabInfo;
            inject: {
                hooks: {
                    tabInfo: SlotHookFactory<'sidebar.right.tab.guide', UseSidebarRightTabInfo>;
                };
            };
        };
        'sidebar.right.tab.guide.actions': {
            kind: 'list';
            scope: 'root';
            owner: SidebarRightGuideActionsOwnerProps;
        };
        'sidebar.right.tab.guide.entry': {
            kind: 'keyed';
            scope: 'session';
            owner: SidebarRightGuideEntryOwnerProps;
            hookContext: UseSidebarRightTabInfo;
            inject: {
                hooks: {
                    tabInfo: SlotHookFactory<'sidebar.right.tab.guide.entry', UseSidebarRightTabInfo>;
                };
            };
        };
        'sidebar.right.tab.menu.item': {
            kind: 'list';
            scope: 'session';
            owner: SidebarRightTabMenuOwnerProps;
        };
    }
}
export interface SidebarRightTabNavigation {
    readonly address: string;
    readonly params: SidebarRightNavigationParams;
    readonly revision: number;
}
export type SidebarRightDestination = 'sidebar' | 'float';
export interface SidebarRightTabPlacement {
    readonly paneId?: PaneId;
    readonly preferNewPane?: boolean;
    readonly revealIfOpened?: boolean;
    readonly replaceTab?: boolean;
}
export interface SidebarRightTabCommands {
    readonly refresh?: () => void;
}
export interface SidebarRightTabActions {
    bindCommands(commands: SidebarRightTabCommands): () => void;
    openResource(address: string, options?: SidebarRightTabPlacement & {
        readonly params?: SidebarRightResourceParams;
        readonly destination?: SidebarRightDestination;
    }): void;
    openTab<K extends string>(kind: K, options?: SidebarRightTabPlacement & {
        readonly params?: SidebarRightTabParamsFor<K>;
    }): void;
    close(): void;
}
export interface SidebarRightTabInfo {
    readonly sidebar: {
        readonly expanded: boolean;
        readonly fullscreen: boolean;
    };
    readonly panel: {
        readonly id: PaneId;
        readonly isFloating: boolean;
    };
    readonly tab: TabRecord & {
        readonly refreshShortcut?: ShortcutCatalogEntry | undefined;
        readonly visible: boolean;
        readonly navigation: SidebarRightTabNavigation;
        readonly signal: AbortSignal;
        readonly actions: SidebarRightTabActions;
    };
}
export type UseSidebarRightTabInfo = () => SidebarRightTabInfo;
export interface SidebarRightTabInjected {
    hooks: {
        tabInfo: SlotHookFactory<'sidebar.right.pane.tab', UseSidebarRightTabInfo>;
    };
}
export interface SidebarRightTabMenuOwnerProps {
    tab: TabRecord;
    dismiss: () => void;
}
export interface SidebarRightGuideEntryOwnerProps {
    readonly entryId: string;
    readonly kind: string;
    readonly title: string;
    readonly description?: string;
}
export interface SidebarRightGuideActionEntry {
    readonly id: string;
    readonly label: string;
    readonly pinned: boolean;
}
export interface SidebarRightGuideActionsOwnerProps {
    readonly entries: readonly SidebarRightGuideActionEntry[];
    readonly onOpen: (id: string) => void;
    readonly onPinnedChange: (id: string, pinned: boolean) => void;
    readonly onDismiss: () => void;
}
