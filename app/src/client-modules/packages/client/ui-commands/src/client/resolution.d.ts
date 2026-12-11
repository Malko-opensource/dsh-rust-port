import type {} from "../../../../../../ported/packages/client/locale/src/client/index.locale.js";
import type {} from "../../../../../../ported/packages/client/ui-commands/src/client/index.locale.js";
declare module "../../../ui-slots/src/client/index.js" {
    interface LocaleNamespaceMap {
        "common": import("../../../../../../ported/packages/client/ui-slots/src/client/locale-types.js").LocaleNamespaceMap["common"];
        "command": import("../../../../../../ported/packages/client/ui-slots/src/client/locale-types.js").LocaleNamespaceMap["command"];
    }
}
import type { CommandDescriptor } from "../../../../../../gateway/declarations/packages/interaction/commands/src/types.js";
import type { TranslateNS } from "../../../../../../client-types/packages/client/locale/src/client/index.js";
export declare function claimToken(descriptor: CommandDescriptor, t: TranslateNS<'command'>): string;
