import type {} from "../../../../../../ported/packages/client/locale/src/client/index.locale.js";
import type {} from "../../../../../../ported/packages/experimental/liveshare/src/client/index.locale.js";
declare module "../../../../client/ui-slots/src/client/index.js" {
    interface LocaleNamespaceMap {
        "common": import("../../../../../../ported/packages/client/ui-slots/src/client/locale-types.js").LocaleNamespaceMap["common"];
        "liveshare": import("../../../../../../ported/packages/client/ui-slots/src/client/locale-types.js").LocaleNamespaceMap["liveshare"];
    }
}
/// <reference types="mdast-util-math" preserve="true" />
/// <reference types="react" preserve="true" />
import type { SegmentedControlOption } from "../../../../../../client-type-fragments/packages/client/ui-primitives/src/client/SegmentedControl.js";
import type { PropsLocale } from "../../../../client/ui-slots/src/client/index.js";
import type { NS } from "./locales.js";
import { type ViewerSessionMode } from "../../../../../../ported/packages/experimental/liveshare/src/client/viewer-capabilities.ts";
type Translate = PropsLocale<typeof NS>['t'];
export declare function sessionModeOptions(t: Translate): readonly SegmentedControlOption<ViewerSessionMode>[];
export {};
