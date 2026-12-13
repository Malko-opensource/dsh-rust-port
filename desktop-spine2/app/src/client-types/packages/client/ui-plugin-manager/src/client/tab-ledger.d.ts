/// <reference types="react" preserve="true" />
import type {} from "../../../../../../client-modules/packages/client/ui-plugin-manager/src/client/slot-contract.js";
import type { Context as ClientContext } from "../../../../../../gateway/declarations/vendor/cordis/src/context.js";
import type { HostObservable } from "../../../../../../client-modules/packages/client/ui-slots/src/client/renderer.js";
export interface PluginTab {
    readonly id: string;
    readonly label: string;
}
export declare function tabLedgerSource(ctx: ClientContext): HostObservable<readonly PluginTab[]>;
