/// <reference types="react" preserve="true" />
/// <reference types="react" preserve="true" />
import type { LayoutState, TabRecord } from "../../../../../../../client-modules/packages/client/ui-dockkit/src/client/contract/types.js";
export {};
export {};
export {};
export interface TabRetention {
    /** Whether a visited body survives hiding; omitted means visibility-mounted. */
    readonly keepMounted?: (tab: TabRecord) => boolean;
    /** Whether this layout's Session is on screen; defaults to true. */
    readonly active?: boolean;
}
export {};
