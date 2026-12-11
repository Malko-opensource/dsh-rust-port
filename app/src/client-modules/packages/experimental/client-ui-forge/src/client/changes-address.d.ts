import type {} from "../../../../../../ported/packages/client/locale/src/client/index.locale.js";
import type {} from "./locales.js";
declare module "../../../../client/ui-slots/src/client/index.js" {
    interface LocaleNamespaceMap {
        "common": import("../../../../../../ported/packages/client/ui-slots/src/client/locale-types.js").LocaleNamespaceMap["common"];
        "forgePanel": import("../../../../../../ported/packages/client/ui-slots/src/client/locale-types.js").LocaleNamespaceMap["forgePanel"];
    }
}
import type { SidebarRightTabDefinition } from "../../../../../../client-types/packages/client/ui-sidebar-right/src/client/index.js";
import type { TranslateNS } from "../../../../client/ui-slots/src/client/index.js";
import type { SessionId } from "../../../../../../gateway/declarations/packages/core/session/src/types.js";
import type { NS } from "./locales.js";
export declare const CHANGES_KIND = "forge-changes";
export declare const CHANGES_ID = "@deepseek-ai/dsh-experimental-client-ui-forge/changes";
export type ChangesSource = {
    readonly kind: 'local';
} | {
    readonly kind: 'change';
    readonly url: string;
};
export interface ChangesTarget {
    readonly sessionId: SessionId;
    readonly source: ChangesSource;
}
export interface ChangesParams {
    readonly path?: string;
    readonly lens?: string;
}
declare module "../../../../../../client-types/packages/client/ui-sidebar-right/src/client/index.js" {
    interface SidebarRightResourceParamsMap {
        'forge-changes': ChangesParams;
    }
}
export declare function changesAddress(target: ChangesTarget): string;
export declare function parseChangesAddress(address: string): ChangesTarget | undefined;
export declare function changesTitle(source: ChangesSource, t: TranslateNS<typeof NS>): string;
export declare function changesDefinition(t: TranslateNS<typeof NS>): SidebarRightTabDefinition;
