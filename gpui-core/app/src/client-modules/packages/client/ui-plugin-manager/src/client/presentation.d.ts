import type {} from "../../../../../../ported/packages/client/locale/src/client/index.locale.js";
import type {} from "../../../../../../ported/packages/client/ui-plugin-manager/src/client/index.locale.js";
declare module "../../../ui-slots/src/client/index.js" {
    interface LocaleNamespaceMap {
        "common": import("../../../../../../ported/packages/client/ui-slots/src/client/locale-types.js").LocaleNamespaceMap["common"];
        "pluginManager": import("../../../../../../ported/packages/client/ui-slots/src/client/locale-types.js").LocaleNamespaceMap["pluginManager"];
    }
}
import type { ManagementError, Registry, RestartReason } from "../../../../../../gateway/declarations/packages/api/remotes/src/client/index.js";
import type { PropsLocale } from "../../../ui-slots/src/client/index.js";
import type { ManagerNotice, PackageRow, PackageView, PluginManagerFace } from "./manager-store.js";
export type Translate = PropsLocale<'pluginManager'>['t'];
export declare function registryText(registry: Registry, t: Translate, resolved: string | null): {
    name: string;
    host: string;
};
export declare function managementText(error: ManagementError & {
    readonly installing?: true;
}, t: Translate): string;
export declare function shortName(name: string): string;
export declare function packageText(pkg: Pick<PackageView, 'name' | 'meta'>, resolveText: PluginManagerFace['resolveText']): {
    title: string;
    description: string | undefined;
    beta: boolean;
};
export declare function rowText(row: Pick<PackageRow, 'moduleName' | 'meta'>, resolveText: PluginManagerFace['resolveText']): {
    title: string;
    description: string | undefined;
};
export declare function restartText(key: 'restartNotice' | 'installDoneRestart', reason: RestartReason | undefined, t: Translate): string;
export declare function noticeText(notice: ManagerNotice, t: Translate): string;
