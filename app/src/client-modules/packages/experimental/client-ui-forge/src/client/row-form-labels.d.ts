import type {} from "../../../../../../ported/packages/client/locale/src/client/index.locale.js";
import type {} from "./locales.js";
declare module "../../../../client/ui-slots/src/client/index.js" {
    interface LocaleNamespaceMap {
        "common": import("../../../../../../ported/packages/client/ui-slots/src/client/locale-types.js").LocaleNamespaceMap["common"];
        "forgePanel": import("../../../../../../ported/packages/client/ui-slots/src/client/locale-types.js").LocaleNamespaceMap["forgePanel"];
    }
}
/// <reference types="mdast-util-math" preserve="true" />
/// <reference types="react" preserve="true" />
import type { SettingsFormLabels } from "../../../../../../client-type-fragments/packages/client/ui-primitives/src/client/settings-form/SettingsForm.js";
import type { PropsLocale } from "../../../../client/ui-slots/src/client/index.js";
import type { ForgePanelKey, NS } from "./locales.js";
export declare function rowFormLabels(t: PropsLocale<typeof NS>['t'], unavailable: ForgePanelKey): SettingsFormLabels;
