import type { ReactNode, HTMLAttributes } from "../../../../../../../presentation-types.js";
import type { DockIntents, DockLabels, TabMenuExtras, TabRenderer } from "../../../../../../../client-modules/packages/client/ui-dockkit/src/client/contract/adapter.js";
import type { LayoutState, PaneId, TabId, TabRecord } from "../../../../../../../client-modules/packages/client/ui-dockkit/src/client/contract/types.js";
import type { HalvesFit } from "../../../../../../../client-modules/packages/client/ui-dockkit/src/client/engine/geometry.js";
import { type TabRetention } from "./TabLayout.js";
export interface DockSurfaceProps {
    readonly state: LayoutState;
    /**
     * Whether another pane may still be created: the pane budget. Width is the
     * kit's own concern — a pane too narrow for two working halves keeps its
     * split control disabled with `labels.splitPaneNarrow` (see README).
     */
    readonly canSplit: boolean;
    /** Hide a blocked split control — pane budget spent or pane too narrow — instead of rendering it disabled; defaults to false. */
    readonly hideSplitWhenBlocked?: boolean;
    /** Body drop geometry: all edge bands, or left/right halves with whole-pane moves once splitting is unavailable. */
    readonly dropZones?: 'edges' | 'horizontal';
    /** Smallest share a divider may leave a pane; defaults to the kit's fraction. */
    readonly minPaneFraction?: number;
    /**
     * Whether a pane's strip draws the add control. Called per docked pane on
     * every render; omit to draw one in every pane. `false` leaves the strip's
     * end controls where they are and the chips as the only shrinking part.
     */
    readonly canAddTab?: (paneId: PaneId) => boolean;
    /**
     * Whether a tab may close via its close control, menu item, or middle click. Called
     * per rendered chip on every render; omit to keep every tab closable.
     * `false` blocks these routes without moving the chip: the close control
     * paints over the title's end rather than beside it, so the chip is the same
     * width either way. The menu still opens and carries the embedder's items.
     */
    readonly canCloseTab?: (tabId: TabId) => boolean;
    readonly intents: DockIntents;
    readonly labels: DockLabels;
    readonly renderTab: TabRenderer;
    /**
     * What a tab's chip shows as its title; omit to show the record's `title`
     * text. An embedder-internal seam: the Sidebar dispatches it to a per-kind
     * slot, and nothing outside that embedder is expected to supply it.
     */
    readonly renderTabTitle?: TabRenderer;
    /** Whether the embedder popup is preparing or visible; suppresses tab tooltips. */
    readonly tabMenuOpen?: boolean | undefined;
    /** Override the kit popup; the embedder owns rendering and dismissal. */
    readonly getTabTriggerProps?: ((tab: TabRecord, paneId: PaneId, handlers?: Pick<HTMLAttributes<HTMLElement>, 'onContextMenu' | 'onKeyDown' | 'tabIndex'>) => Pick<HTMLAttributes<HTMLElement>, 'onContextMenu' | 'onKeyDown' | 'tabIndex'>) | undefined;
    /** Extra rows for the kit popup; ignored when getTabTriggerProps is supplied. */
    readonly renderTabMenuItems?: TabMenuExtras;
    /**
     * Surface-wide controls, drawn at the far end of the top-right pane's tab
     * strip so the surface needs no header of its own. The kit places them; what
     * they do is the embedder's.
     */
    readonly chrome?: ReactNode;
    /**
     * Called with the room rule's latest readings whenever they change, so an
     * embedder driving splits programmatically can honour the same rule the
     * split control does. A pane absent from the map has not been measured.
     */
    readonly onRoom?: (fits: ReadonlyMap<PaneId, HalvesFit>) => void;
}
export type DockLayoutProps = DockSurfaceProps & TabRetention;
export {};
