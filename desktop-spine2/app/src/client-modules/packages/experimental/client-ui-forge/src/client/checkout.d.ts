import type {} from "../../../../../../ported/packages/client/locale/src/client/index.locale.js";
import type {} from "./locales.js";
declare module "../../../../client/ui-slots/src/client/index.js" {
    interface LocaleNamespaceMap {
        "common": import("../../../../../../ported/packages/client/ui-slots/src/client/locale-types.js").LocaleNamespaceMap["common"];
        "forgePanel": import("../../../../../../ported/packages/client/ui-slots/src/client/locale-types.js").LocaleNamespaceMap["forgePanel"];
    }
}
import type { PropsLocale } from "../../../../client/ui-slots/src/client/index.js";
import type { ForgePanelState } from "../../../../../../gateway/declarations/packages/experimental/client-ui-forge/src/types.js";
import type { NS } from "./locales.js";
type Translate = PropsLocale<typeof NS>['t'];
export interface CheckoutLabel {
    readonly name: string | null;
    readonly detached: boolean;
    readonly kind: string;
    readonly tooltip: string;
    readonly missing: boolean;
    readonly path: string;
    readonly worktree: boolean;
}
export declare function checkoutLabel(state: ForgePanelState, home: string | undefined, t: Translate): CheckoutLabel | undefined;
export {};
