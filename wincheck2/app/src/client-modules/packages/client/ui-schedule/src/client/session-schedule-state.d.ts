import type { HostObservable, SnapshotSelectorHook } from "../../../ui-slots/src/client/index.js";
import type { SessionId } from "../../../../../../gateway/declarations/packages/core/session/src/types.js";
import type { ScheduleCatalogEntry } from "../../../../../../gateway/declarations/packages/schedule/schedule/src/client.js";
import type { CatalogSnapshot } from "./catalog-source.js";
export type SessionScheduleCatalogHook = SnapshotSelectorHook<CatalogSnapshot<ScheduleCatalogEntry>>;
export type SessionScheduleCatalogObservable = HostObservable<CatalogSnapshot<ScheduleCatalogEntry>>;
export interface SessionScheduleFacts {
    readonly hasActive: boolean;
    readonly records: readonly ScheduleCatalogEntry[];
}
export declare function selectSessionScheduleFacts(snapshot: CatalogSnapshot<ScheduleCatalogEntry>, sessionId: SessionId): SessionScheduleFacts;
export declare function useSessionScheduleFacts(useCatalog: SessionScheduleCatalogHook, sessionId: SessionId): SessionScheduleFacts;
