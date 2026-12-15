import { trajectoryRecordId } from "./trajectory-record.js";
const CONTENT_ROW_HEIGHT = 30;
const COLLAPSED_SUMMARY_HEIGHT = 20;
const TERMINAL_BOUNDARY_HEIGHT = 9;
export function trajectoryVirtualRecordKey(record) {
    const identity = encodeURIComponent(trajectoryRecordId(record.cell));
    return record.collapsedSummaryKind === undefined
        ? identity
        : `${identity}\u0000summary\u0000${record.collapsedSummaryKind}`;
}
export function groupTrajectoryVirtualRows(records) {
    const rows = [];
    let pending = [];
    for (const [logicalIndex, record] of records.entries()) {
        const entry = { logicalIndex, record };
        if (record.cell.requestOnly === true) {
            pending.push(entry);
            continue;
        }
        const entries = [...pending, entry];
        pending = [];
        rows.push({
            entries,
            height: record.collapsedSummaryKind === undefined
                ? CONTENT_ROW_HEIGHT
                : COLLAPSED_SUMMARY_HEIGHT,
            key: trajectoryVirtualRecordKey(record),
        });
    }
    if (pending.length > 0) {
        rows.push({
            entries: pending,
            height: TERMINAL_BOUNDARY_HEIGHT,
            key: pending.map(candidate => trajectoryVirtualRecordKey(candidate.record)).join('|'),
        });
    }
    return rows;
}
