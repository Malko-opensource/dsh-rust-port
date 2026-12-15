import type {} from "../../../../../../ported/packages/client/locale/src/client/index.locale.js";
import type {} from "../../../../../../ported/packages/client/ui-deliverables/src/client/index.locale.js";
declare module "../../../ui-slots/src/client/index.js" {
    interface LocaleNamespaceMap {
        "common": import("../../../../../../ported/packages/client/ui-slots/src/client/locale-types.js").LocaleNamespaceMap["common"];
        "deliverables": import("../../../../../../ported/packages/client/ui-slots/src/client/locale-types.js").LocaleNamespaceMap["deliverables"];
    }
}
import type { SidebarRightTabDefinition } from "../../../../../../client-types/packages/client/ui-sidebar-right/src/client/index.js";
import type { TranslateNS } from "../../../../../../client-types/packages/client/locale/src/client/index.js";
import type { NS } from "../../../../../../ported/packages/client/ui-deliverables/src/client/locales.ts";
export declare const CHANGES_REVIEW_KIND = "changes-review";
export declare const CHANGES_REVIEW_ID = "@deepseek-ai/dsh-client-ui-deliverables";
export interface ChangesReviewParams {
    index?: number;
}
declare module "../../../../../../client-types/packages/client/ui-sidebar-right/src/client/index.js" {
    interface SidebarRightResourceParamsMap {
        'changes-review': ChangesReviewParams;
    }
}
export declare function changesReviewDefinition(t: TranslateNS<typeof NS>): SidebarRightTabDefinition;
