/// <reference types="react" preserve="true" />
import type { ObservableSnapshot } from "../../../../../../ported/packages/client/store/src/client/contract.ts";
import type { SessionId } from "../../../../../../gateway/declarations/packages/core/session/src/types.js";
import type { TabId, TabRecord } from "../../../../../../client-modules/packages/client/ui-dockkit/src/client/contract/types.js";
export interface SidebarRightOpenTab {
    readonly sessionId: SessionId;
    readonly tabId: TabId;
    readonly kind: string;
    readonly contentId: string;
}
export declare class SidebarTabInventory {
    private readonly sessions;
    private readonly snapshot;
    readonly source: ObservableSnapshot<readonly SidebarRightOpenTab[]>;
    constructor();
    update(sessionId: SessionId, tabs: readonly TabRecord[]): void;
    remove(sessionId: SessionId): void;
    private publish;
}
