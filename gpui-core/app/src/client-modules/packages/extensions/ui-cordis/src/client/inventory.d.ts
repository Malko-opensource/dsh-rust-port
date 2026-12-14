import type { HostObservable } from "../../../../client/ui-slots/src/client/index.js";
import type { CordisDynamicPort, CordisInventoryRow } from "./dynamic-port.js";
import type { CordisDynamicPluginId } from "./events.js";
export interface CordisInventorySnapshot {
    readonly rows: readonly CordisInventoryRow[];
    readonly removed: ReadonlySet<CordisDynamicPluginId>;
    readonly read: boolean;
    readonly error?: string | undefined;
}
export interface CordisInventory extends HostObservable<CordisInventorySnapshot> {
    refresh(): void;
    retire(pluginId: CordisDynamicPluginId): void;
    reset(): void;
}
export declare function createCordisInventory(port: CordisDynamicPort, onError: (error: unknown) => void): CordisInventory;
