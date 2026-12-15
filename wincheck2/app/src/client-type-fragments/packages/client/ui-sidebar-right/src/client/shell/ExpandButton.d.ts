import type {} from "../../../../../../../client-types/packages/client/ui-conversation/src/client/index.js";
import type {} from "../../../../../../../client-types/packages/client/ui-responsive/src/client/index.js";
/// <reference types="react" preserve="true" />
import type { ShortcutCatalogEntry } from "../../../../../../../client-types/packages/client/shortcuts/src/client/index.js";
import type { InjectFace, HostObservable } from "../../../../../../../client-modules/packages/client/ui-slots/src/client/index.js";
import type { PropsLocale, PropsRuntime, PropsStore } from "../../../../../../../client-modules/packages/client/ui-slots/src/client/index.js";
import type { createSidebarRightStore } from "../../../../../../../client-types/packages/client/ui-sidebar-right/src/client/stores.js";
export type ExpandButtonProps = PropsRuntime<'conversation.session.header.corner'> & PropsStore<ReturnType<typeof createSidebarRightStore>> & PropsLocale<'sidebarRight'> & InjectFace<{
    hooks: {
        shortcuts: HostObservable<readonly ShortcutCatalogEntry[]>;
    };
}>;
export {};
