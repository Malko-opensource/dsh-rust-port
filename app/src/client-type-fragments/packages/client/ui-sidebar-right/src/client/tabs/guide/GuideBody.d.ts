/// <reference types="react" preserve="true" />
import type { ShortcutCatalogEntry } from "../../../../../../../../client-types/packages/client/shortcuts/src/client/index.js";
import type { ObservableSnapshot } from "../../../../../../../../ported/packages/client/store/src/client/contract.ts";
import type { InjectFace, PropsLocale, PropsRenderSlots, PropsRuntime } from "../../../../../../../../client-modules/packages/client/ui-slots/src/client/index.js";
import type { SidebarRightGuideBox } from "../../../../../../../../client-types/packages/client/ui-sidebar-right/src/client/tab-registry.js";
export interface GuideInjected {
    /** The registry's guide entries in `order`; observable, so a type registering later appears. */
    readonly hooks: {
        readonly shortcuts: ObservableSnapshot<readonly ShortcutCatalogEntry[]>;
        readonly guideEntries: ObservableSnapshot<readonly SidebarRightGuideBox[]>;
        /** Unpinned `kind:id` card ids held in memory until plugin reload. */
        readonly entryPins: ObservableSnapshot<readonly string[]>;
        /** Whether `sidebar.right.tab.guide.actions` has registrations. */
        readonly entryActions: ObservableSnapshot<boolean>;
    };
    /**
     * Show or unpin one guide card; cards of kind `files` are ignored.
     * @param id - `kind:id` card id.
     * @param pinned - Whether the card shows on the guide.
     */
    readonly setPinned: (id: string, pinned: boolean) => void;
}
export type GuideBodyProps = PropsRuntime<'sidebar.right.pane.tab'> & PropsRenderSlots<'sidebar.right.tab.guide' | 'sidebar.right.tab.guide.entry' | 'sidebar.right.tab.guide.actions'> & InjectFace<GuideInjected> & PropsLocale<'sidebarRight'>;
export {};
