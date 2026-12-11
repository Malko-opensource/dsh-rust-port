import type { SessionId } from "../../../../../../gateway/declarations/packages/api/remotes/src/client/index.js";
import type { HostObservable } from "../../../../client/ui-slots/src/client/index.js";
import type { CordisDynamicPackageId, CordisDynamicPluginId, CordisDynamicPluginRunId } from "./events.js";
export type CordisToolViewKey = `${CordisDynamicPluginId}.${CordisDynamicPackageId}`;
export interface CordisRunCardPointer {
    readonly key: CordisToolViewKey;
    readonly callId: string;
    readonly seq: number;
    readonly pluginRunId: CordisDynamicPluginRunId;
}
export interface CordisRunCardStore extends HostObservable<ReadonlyMap<CordisToolViewKey, CordisRunCardPointer>> {
    observe(pointer: CordisRunCardPointer): void;
}
export declare class CordisRunCardRegistry {
    private readonly sessions;
    forSession(sessionId: SessionId): CordisRunCardStore;
}
export declare function cordisToolViewKey(pluginId: CordisDynamicPluginId, packageId: CordisDynamicPackageId): CordisToolViewKey;
