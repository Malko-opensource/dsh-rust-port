import type { RefCallback } from "../../../../../../../presentation-types.js";
import type { InjectFace, PropsLocale, PropsRenderFactories, PropsRenderSlots, PropsRuntime, SlotHookFactory } from "../../../../ui-slots/src/client/index.js";
import type { ObservableSnapshot } from "../../../../../../../ported/packages/client/store/src/client/contract.ts";
import type { WorkspaceId } from "../../../../../../../client-types/packages/api/workspace-controller/src/client/index.js";
import type { ShortcutCatalogEntry } from "../../../../../../../client-types/packages/client/shortcuts/src/client/index.js";
import type { MainPanelId } from "../../../../../../../client-types/packages/client/ui-layout/src/client/index.js";
import type { ProductEventMap } from "../../../../product-analytics/src/client/index.js";
declare module "../../../../ui-slots/src/client/index.js" {
    interface SlotFactoryMap {
        'sidebar.panel.icon': {
            scope: 'root';
            props: SidebarPanelIconOwnerProps & {
                readonly id: string;
            };
            children: {
                'sidebar.panellist': {
                    kind: 'list';
                    scope: 'root';
                };
            };
        };
        'sidebar.panel.trailing': {
            scope: 'root';
            props: SidebarPanelTrailingOwnerProps & {
                readonly id: string;
            };
            children: {
                'sidebar.panellist.trailing': {
                    kind: 'list';
                    scope: 'root';
                    inline: true;
                };
            };
        };
    }
    interface SlotMap {
        'sidebar.toggle.badge': {
            kind: 'single';
            scope: 'root';
            owner: Record<never, never>;
        };
        'sidebar.brand.mark': {
            kind: 'single';
            scope: 'root';
            owner: SidebarBrandMarkOwnerProps;
        };
        'sidebar.brand.name': {
            kind: 'single';
            scope: 'root';
            owner: SidebarBrandNameOwnerProps;
        };
        'sidebar.panellist': {
            kind: 'list';
            scope: 'root';
            owner: SidebarPanelIconOwnerProps;
        };
        'sidebar.panellist.trailing': {
            kind: 'list';
            scope: 'root';
            inline: true;
            owner: SidebarPanelTrailingOwnerProps;
        };
        'sidebar.panellist.actions': {
            kind: 'list';
            scope: 'root';
            owner: SidebarPanelActionsOwnerProps;
        };
        'sidebar.workspaces': {
            kind: 'single';
            scope: 'root';
            owner: SidebarSectionOwnerProps;
            hookContext: SidebarSectionHookContext;
            inject: SidebarSectionInjected;
        };
        'sidebar.settings': {
            kind: 'single';
            scope: 'root';
            owner: SidebarSettingsOwnerProps;
        };
        'sidebar.footer.action': {
            kind: 'list';
            scope: 'root';
            owner: SidebarFooterActionOwnerProps;
        };
        'sidebar.session.action': {
            kind: 'hoc';
            scope: 'root';
            owner: SidebarSessionActionOwnerProps;
        };
    }
}
export interface SidebarBrandMarkOwnerProps {
    size: number;
}
export interface SidebarBrandNameOwnerProps {
    children?: never;
}
export interface SidebarPanelIconOwnerProps {
    size: number;
    active: boolean;
}
export interface SidebarPanelTrailingOwnerProps {
    wide: boolean;
    active: boolean;
}
export interface SidebarPanelMetadata {
    id: MainPanelId;
    order: number;
    label: string;
}
export interface SidebarPanelActionEntry {
    readonly id: string;
    readonly label: string;
    readonly pinned: boolean;
    readonly active?: boolean;
}
export interface SidebarPanelActionsOwnerProps {
    readonly entries: readonly SidebarPanelActionEntry[];
    readonly onOpen: (id: string) => void;
    readonly onPinnedChange: (id: string, pinned: boolean) => void;
    readonly onDismiss: () => void;
}
export interface SidebarSectionOwnerProps {
    wide: boolean;
    expandSidebar: () => void;
}
export interface SectionScroller {
    readonly bindScrollerRef: RefCallback<HTMLElement>;
}
export type UseSectionScroller = () => SectionScroller;
export interface SidebarSectionHookContext {
    readonly useSectionScroller: UseSectionScroller;
}
export interface SidebarSectionInjected {
    hooks: {
        sectionScroller: SlotHookFactory<'sidebar.workspaces', UseSectionScroller>;
    };
}
export interface SidebarSettingsOwnerProps {
    wide: boolean;
}
export interface SidebarFooterActionOwnerProps {
    wide: boolean;
}
export interface SidebarSessionActionOwnerProps {
    wide: boolean;
}
export type SidebarRootInjected = {
    startSession: (workspaceId?: WorkspaceId) => void;
    toggleSidebar: () => void;
    selectPanel: (id: MainPanelId) => void;
    setPinned: (id: string, pinned: boolean) => void;
    trackEntryClick: (attributes: ProductEventMap['sidebar_menu_click']) => void;
    hooks: {
        panels: ObservableSnapshot<readonly SidebarPanelMetadata[]>;
        shortcuts: ObservableSnapshot<readonly ShortcutCatalogEntry[]>;
        entryPins: ObservableSnapshot<readonly string[]>;
        entryActions: ObservableSnapshot<boolean>;
    };
};
export type SidebarRootComponentProps = PropsRuntime<'sidebar'> & PropsRenderSlots<'sidebar.brand.mark' | 'sidebar.brand.name' | 'sidebar.toggle.badge' | 'sidebar.panellist.actions' | 'sidebar.workspaces' | 'sidebar.settings' | 'sidebar.footer.action' | 'sidebar.session.action'> & PropsRenderFactories & InjectFace<SidebarRootInjected> & PropsLocale<'sidebar'>;
