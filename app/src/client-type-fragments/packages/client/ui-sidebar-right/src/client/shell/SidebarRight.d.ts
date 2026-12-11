/// <reference types="react" preserve="true" />
/// <reference types="react" preserve="true" />
import type { ContextMenuTarget } from "../../../../../../../client-types/packages/client/ui-context-menu/src/client/index.js";
import type { ShortcutCatalogEntry } from "../../../../../../../client-types/packages/client/shortcuts/src/client/index.js";
import type { HostObservable, InjectFace, PropsLocale, PropsRenderSlots, PropsRuntime, PropsStore } from "../../../../../../../client-modules/packages/client/ui-slots/src/client/index.js";
import type { DockIntents } from "../../../../../../../client-modules/packages/client/ui-dockkit/src/client/contract/adapter.js";
import type { DockSurfaceProps } from "../../../../ui-dockkit/src/client/components/DockSurface.js";
import type { TabId, TabRecord } from "../../../../../../../client-modules/packages/client/ui-dockkit/src/client/contract/types.js";
import type { HalvesFit } from "../../../../../../../client-modules/packages/client/ui-dockkit/src/client/engine/geometry.js";
import type { PaneId } from "../../../../../../../client-modules/packages/client/ui-dockkit/src/client/contract/types.js";
import type { SidebarRightFlash, SidebarRightOpenTabOptions } from "../../../../../../../client-types/packages/client/ui-sidebar-right/src/client/service.js";
import type { SidebarRightTabDefinition } from "../../../../../../../client-types/packages/client/ui-sidebar-right/src/client/tab-registry.js";
import type { createSidebarRightStore, SurfaceState } from "../../../../../../../client-types/packages/client/ui-sidebar-right/src/client/stores.js";
import type { TabOccurrence } from "../../../../../../../client-types/packages/client/ui-sidebar-right/src/client/tab-domain.js";
import type { SidebarRightTabNavigation } from "../../../../../../../client-modules/packages/client/ui-sidebar-right/src/client/contract/slots.js";
import type {} from "../../../../../../../gateway/declarations/packages/core/session/src/types.js";
type Store = PropsStore<ReturnType<typeof createSidebarRightStore>>;
type Children = PropsRenderSlots<'sidebar.right.pane.tab' | 'sidebar.right.pane.tab.title'>;
export interface SidebarRightPresentation {
    /** Whether the panel is drawn at all. */
    readonly shown: boolean;
    /** Whether the drawn panel wants the conversation to make room for it. */
    readonly track: boolean;
    /** Whether the panel fills the viewport, independently of its retained track. */
    readonly fullscreen: boolean;
}
export interface SidebarRightInjected {
    /**
     * Report the panel's presentation to the frame.
     *
     * The frame sizes the track and places the resize handle; this only tells it
     * the composition of the facts this package owns, and is called whenever that
     * composition changes.
     */
    readonly syncPresentation: (presentation: SidebarRightPresentation) => void;
    /**
     * Record this seat's room rule for `ctx.sidebarRight`'s splits, replacing its previous one.
     *
     * The docking kit measures its panes after it renders; the seat forwards each
     * reading, and the service applies it when it splits this seat's Session.
     * @param canSplitPane - whether two working halves of a docked pane would fit; unmeasured panes fit.
     */
    readonly measureRoom: (canSplitPane: (paneId: PaneId) => boolean) => void;
    /**
     * Record whether the frame width this seat renders at presents an expanded panel fullscreen automatically.
     *
     * The fullscreen command reads the latest report: while it holds, the command
     * closes the panel instead of switching its recorded mode.
     * @param autoFullscreen - whether the frame is narrower than the automatic fullscreen width.
     */
    readonly reportAutoFullscreen: (autoFullscreen: boolean) => void;
    /**
     * The navigation face's `openTab`, for the strip's add control: a new tab is
     * the guide opened by kind, through the same path as every other open.
     */
    readonly openTab: (kind: string, options?: SidebarRightOpenTabOptions) => void;
    /** Close through the resource owner's cleanup handler. */
    readonly closeTab: (tabId: TabId) => void;
    /** Split through the same controller as keyboard commands. */
    readonly splitPane: (paneId: PaneId) => void;
    /** Toggle the dock panel using its current display mode. */
    readonly toggleFullscreen: () => void;
    readonly hooks: {
        readonly contextMenuTarget: HostObservable<ContextMenuTarget | null>;
        readonly shortcuts: HostObservable<readonly ShortcutCatalogEntry[]>;
        readonly tabTypes: HostObservable<readonly SidebarRightTabDefinition[]>;
        /** This Session's latest request to make the pane holding a revealed tab glow. */
        readonly flash: HostObservable<SidebarRightFlash | undefined>;
    };
    readonly keyedHooks: {
        readonly tabNavigation: (key: string) => HostObservable<SidebarRightTabNavigation>;
    };
    /** Read a committed record's lifetime; never creates an occurrence. */
    readonly occurrence: (tab: Pick<TabRecord, 'id'>) => TabOccurrence;
}
export type RightbarSeatProps = PropsRuntime<'rightbar.session'> & Children & Store & PropsLocale<'sidebarRight'> & InjectFace<SidebarRightInjected>;
export {};
