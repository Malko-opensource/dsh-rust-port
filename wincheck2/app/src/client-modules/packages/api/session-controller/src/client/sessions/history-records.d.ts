import type { SessionHistoryRecord } from "../../../../../../../gateway/declarations/packages/api/session-controller/src/types.js";
import type { SessionEventLikeEntry, SessionLiveEventEntry } from "../contract/events.js";
export declare function historyEntries(records: readonly SessionHistoryRecord[]): readonly SessionEventLikeEntry[];
export declare function historyRecords(entries: readonly SessionLiveEventEntry[]): readonly SessionHistoryRecord[];
export declare function historyRecordFirstSeq(record: SessionHistoryRecord): number;
export declare function historyRecordLastSeq(record: SessionHistoryRecord): number;
