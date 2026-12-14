import type {} from "../../../../../../ported/packages/client/locale/src/client/index.locale.js";
import type {} from "../../../../../../ported/packages/client/ui-sidebar-right/src/client/contract/slots.locale.js";
declare module "../../../ui-slots/src/client/index.js" {
    interface LocaleNamespaceMap {
        "common": import("../../../../../../ported/packages/client/ui-slots/src/client/locale-types.js").LocaleNamespaceMap["common"];
        "sidebarRight": import("../../../../../../ported/packages/client/ui-slots/src/client/locale-types.js").LocaleNamespaceMap["sidebarRight"];
    }
}
/// <reference types="react" preserve="true" />
import type { ShortcutCatalogEntry } from "../../../../../../client-types/packages/client/shortcuts/src/client/index.js";
import type { DockLabels } from "../../../ui-dockkit/src/client/contract/adapter.js";
import type { TranslateNS } from "../../../../../../client-types/packages/client/locale/src/client/index.js";
export declare function dockLabels(t: TranslateNS<'sidebarRight'>, split?: ShortcutCatalogEntry, close?: ShortcutCatalogEntry): DockLabels;
