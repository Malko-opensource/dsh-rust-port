import type {} from "../../../../../../ported/packages/client/locale/src/client/index.locale.js";
import type {} from "../../../../../../ported/packages/client/ui-open-in-app/src/client/index.locale.js";
declare module "../../../ui-slots/src/client/index.js" {
    interface LocaleNamespaceMap {
        "common": import("../../../../../../ported/packages/client/ui-slots/src/client/locale-types.js").LocaleNamespaceMap["common"];
        "open-in-app": import("../../../../../../ported/packages/client/ui-slots/src/client/locale-types.js").LocaleNamespaceMap["open-in-app"];
    }
}
import type { Context } from "../../../../../../gateway/declarations/vendor/cordis/src/context.js";
import type { PropsLocale } from "../../../ui-slots/src/client/index.js";
import type { OpenInAppController } from "./controller.js";
import type { OpenInAppToastSource } from "../../../../../../client-type-fragments/packages/client/ui-open-in-app/src/client/open-toast.js";
export declare function registerSessionOpenWith(ctx: Context, controller: OpenInAppController, t: PropsLocale<'open-in-app'>['t'], report: OpenInAppToastSource['report']): void;
