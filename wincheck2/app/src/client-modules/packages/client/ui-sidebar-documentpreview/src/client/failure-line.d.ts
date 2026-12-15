import type {} from "../../../../../../ported/packages/client/locale/src/client/index.locale.js";
import type {} from "../../../../../../ported/packages/client/ui-sidebar-documentpreview/src/client/index.locale.js";
declare module "../../../ui-slots/src/client/index.js" {
    interface LocaleNamespaceMap {
        "common": import("../../../../../../ported/packages/client/ui-slots/src/client/locale-types.js").LocaleNamespaceMap["common"];
        "sidebarDocumentPreview": import("../../../../../../ported/packages/client/ui-slots/src/client/locale-types.js").LocaleNamespaceMap["sidebarDocumentPreview"];
    }
}
import type { RemoteFailure } from "../../../../../../gateway/declarations/packages/api/remotes/src/client/index.js";
import type { TranslateNS } from "../../../../../../client-types/packages/client/locale/src/client/index.js";
export declare function failureLine(t: TranslateNS<'sidebarDocumentPreview'>, failure: RemoteFailure): string;
export type EmptyFailureRecourse = 'open' | 'retry' | 'none';
export declare function emptyFailureRecourse(failure: RemoteFailure): EmptyFailureRecourse;
