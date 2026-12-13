import type {} from "../../../../../../ported/packages/client/locale/src/client/index.locale.js";
import type {} from "../../../../../../ported/packages/client/ui-plan/src/client/index.locale.js";
declare module "../../../ui-slots/src/client/index.js" {
    interface LocaleNamespaceMap {
        "common": import("../../../../../../ported/packages/client/ui-slots/src/client/locale-types.js").LocaleNamespaceMap["common"];
        "plan": import("../../../../../../ported/packages/client/ui-slots/src/client/locale-types.js").LocaleNamespaceMap["plan"];
    }
}
import type { RemoteFailure } from "../../../../../../gateway/declarations/packages/typert/protocol/src/types.js";
import type { TranslateNS } from "../../../../../../client-types/packages/client/locale/src/client/index.js";
export declare function planFailureLine(t: TranslateNS<'plan'>, failure: RemoteFailure): string;
