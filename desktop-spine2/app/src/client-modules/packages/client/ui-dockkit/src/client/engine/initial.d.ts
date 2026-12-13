import type { DockMode, LayoutState, TabId, TabRecord } from "../contract/types.js";
import type { Mint } from "../../../../../../../client-types/packages/client/ui-dockkit/src/client/engine/planner.js";
export interface IdMinter {
    readonly next: Mint;
}
export declare function createIdMinter(seed?: number): IdMinter;
export type TabFactory = (id: TabId) => TabRecord;
export declare function createInitialState(minter: IdMinter, makeInitialTab?: TabFactory, mode?: DockMode): LayoutState;
