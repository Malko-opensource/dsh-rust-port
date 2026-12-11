import type { RemoteResult } from "../../../../../../gateway/declarations/packages/api/remotes/src/client/index.js";
import type { HostObservable } from "../../../ui-slots/src/client/index.js";
import type { ScheduleDeleteResult, ScheduleId, ScheduleRecord } from "../../../../../../gateway/declarations/packages/schedule/schedule/src/client.js";
export type CatalogDeleteOutcome = 'deleted' | 'failed' | 'pending';
export interface CatalogSnapshot<Item extends {
    readonly id: ScheduleId;
} = ScheduleRecord> {
    readonly records: readonly Item[];
    readonly status: 'loading' | 'ready' | 'error';
    readonly deleting: readonly ScheduleId[];
    readonly settled: boolean;
    readonly readRequest: number;
    readonly readSettled: number;
}
export interface CatalogDependencies<Item extends {
    readonly id: ScheduleId;
} = ScheduleRecord> {
    readonly list: () => Promise<RemoteResult<Item[]>>;
    readonly remove: (id: ScheduleId) => Promise<RemoteResult<ScheduleDeleteResult>>;
    readonly subscribeChanged: (listener: () => void) => () => void;
    readonly subscribeReset: (listener: () => void) => () => void;
}
export interface CatalogInjected<Item extends {
    readonly id: ScheduleId;
} = ScheduleRecord> {
    readonly hooks: {
        readonly catalog: HostObservable<CatalogSnapshot<Item>>;
    };
    readonly onDelete: (id: ScheduleId) => Promise<CatalogDeleteOutcome>;
    readonly onRetry: (since?: number) => Promise<void>;
}
export declare function createCatalogSource<Item extends {
    readonly id: ScheduleId;
} = ScheduleRecord>(deps: CatalogDependencies<Item>): CatalogInjected<Item> & {
    readonly retainCreated: (record: Item) => void;
};
