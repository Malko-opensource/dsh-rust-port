import type { SessionId } from "../../../../../../gateway/declarations/packages/api/remotes/src/client/index.js";
import type { CordisDynamicPluginId, DynamicCordisInventoryRow } from "./events.js";
export type CordisActionResult = {
    readonly ok: true;
} | {
    readonly ok: false;
    readonly message: string;
};
export interface CordisDynamicPort {
    stop(sessionId: SessionId, pluginId: CordisDynamicPluginId): Promise<CordisActionResult>;
    remove(sessionId: SessionId, pluginId: CordisDynamicPluginId): Promise<CordisActionResult>;
    inventory(): Promise<readonly DynamicCordisInventoryRow[]>;
}
export type CordisInventoryRow = DynamicCordisInventoryRow;
