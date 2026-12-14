/// <reference types="react" preserve="true" />
import type {} from "../../../ui-settings/src/client/config-form.js";
import type {} from "../../../../../../client-modules/packages/client/ui-settings/src/client/contract/slots.js";
import type {} from "../../../../../../client-modules/packages/client/ui-plugin-manager/src/client/slot-contract.js";
export {};
import type { Context as ClientContext } from "../../../../../../gateway/declarations/vendor/cordis/src/context.js";
import type { HostObservable } from "../../../../../../client-modules/packages/client/ui-slots/src/client/renderer.js";
export interface OfficialItem {
    readonly id: string;
    readonly label: string;
}
export interface SettingsSectionItem {
    readonly id: string;
    readonly label: string;
    readonly module?: string;
}
export interface ConfigLedger {
    readonly items: readonly OfficialItem[];
    readonly bundles: ReadonlySet<string>;
    readonly rows: ReadonlySet<string>;
    readonly sections: readonly SettingsSectionItem[];
}
export declare function rowConfigKey(bundle: string, rowId: string): string;
export declare function configLedgerSource(ctx: ClientContext): HostObservable<ConfigLedger>;
