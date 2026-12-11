import type {} from "../../../../../../../../ported/packages/client/locale/src/client/index.locale.js";
import type {} from "../../../../../../../../ported/packages/client/ui-sidebar-right/src/client/contract/slots.locale.js";
declare module "../../../../../ui-slots/src/client/index.js" {
    interface LocaleNamespaceMap {
        "common": import("../../../../../../../../ported/packages/client/ui-slots/src/client/locale-types.js").LocaleNamespaceMap["common"];
        "sidebarRight": import("../../../../../../../../ported/packages/client/ui-slots/src/client/locale-types.js").LocaleNamespaceMap["sidebarRight"];
    }
}
import type { TranslateNS } from "../../../../../../../../client-types/packages/client/locale/src/client/index.js";
import type { SidebarRightTabDefinition } from "../../../../../../../../client-types/packages/client/ui-sidebar-right/src/client/tab-registry.js";
export declare const GUIDE_ID = "@deepseek-ai/dsh-client-ui-sidebar-right/guide";
export declare function guideDefinition(t: TranslateNS<'sidebarRight'>): SidebarRightTabDefinition;
