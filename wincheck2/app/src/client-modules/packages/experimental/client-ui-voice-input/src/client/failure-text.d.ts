import type {} from "../../../../../../ported/packages/client/locale/src/client/index.locale.js";
import type {} from "./locales.js";
declare module "../../../../client/ui-slots/src/client/index.js" {
    interface LocaleNamespaceMap {
        "common": import("../../../../../../ported/packages/client/ui-slots/src/client/locale-types.js").LocaleNamespaceMap["common"];
        "voice-input": import("../../../../../../ported/packages/client/ui-slots/src/client/locale-types.js").LocaleNamespaceMap["voice-input"];
    }
}
import type { PropsLocale } from "../../../../client/ui-slots/src/client/index.js";
import type { NS } from "./locales.js";
export declare function failureText(failure: unknown, t: PropsLocale<typeof NS>['t']): string;
