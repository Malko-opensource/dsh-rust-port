import type {} from "../../../../../../client-modules/packages/client/product-analytics/src/client/index.js";
import type {} from "../../../locale/src/client/index.js";
import type {} from "../../../ui-renderer/src/client/index.js";
import type {} from "../../../ui-session/src/client/index.js";
import type { Context as ClientContext } from "../../../../../../gateway/declarations/vendor/cordis/src/context.js";
import { type SidebarKey } from "../../../../../../ported/packages/client/ui-sidebar/src/client/locales.ts";
export type { SidebarBrandMarkOwnerProps, SidebarBrandNameOwnerProps, SidebarFooterActionOwnerProps, SidebarPanelActionEntry, SidebarPanelActionsOwnerProps, SidebarPanelIconOwnerProps, SidebarPanelMetadata, SidebarRootComponentProps, SidebarRootInjected, SidebarSectionOwnerProps, SidebarSessionActionOwnerProps, SidebarSettingsOwnerProps, SectionScroller, SidebarSectionHookContext, SidebarSectionInjected, UseSectionScroller, } from "../../../../../../client-modules/packages/client/ui-sidebar/src/client/contract/slots.js";
export type { SidebarKey } from "../../../../../../ported/packages/client/ui-sidebar/src/client/locales.ts";
declare module "../../../../../../client-modules/packages/client/ui-slots/src/client/index.js" {
    interface LocaleNamespaceMap {
        sidebar: SidebarKey;
    }
}
export declare const inject: string[];
export declare function apply(ctx: ClientContext): void;
