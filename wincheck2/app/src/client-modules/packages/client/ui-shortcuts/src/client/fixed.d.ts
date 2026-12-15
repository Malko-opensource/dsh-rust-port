import type {} from "../../../../../../ported/packages/client/locale/src/client/index.locale.js";
import type {} from "../../../../../../ported/packages/client/ui-shortcuts/src/client/index.locale.js";
declare module "../../../ui-slots/src/client/index.js" {
    interface LocaleNamespaceMap {
        "common": import("../../../../../../ported/packages/client/ui-slots/src/client/locale-types.js").LocaleNamespaceMap["common"];
        "shortcuts": import("../../../../../../ported/packages/client/ui-slots/src/client/locale-types.js").LocaleNamespaceMap["shortcuts"];
    }
}
import type { ShortcutFixedCommand } from "../../../../../../client-types/packages/client/shortcuts/src/client/index.js";
import type { PropsLocale } from "../../../ui-slots/src/client/index.js";
export declare function fixedCommands(t: PropsLocale<'shortcuts'>['t']): readonly ShortcutFixedCommand[];
