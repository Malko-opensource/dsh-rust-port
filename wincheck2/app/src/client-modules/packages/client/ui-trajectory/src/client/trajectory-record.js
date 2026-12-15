export function trajectoryRecordId(cell) {
    if (cell.recordId !== undefined)
        return cell.recordId;
    if (cell.callId !== undefined)
        return `${cell.kind}\u0000call\u0000${cell.callId}`;
    if (cell.sourceSeq !== undefined)
        return `${cell.kind}\u0000seq\u0000${cell.sourceSeq}`;
    return `${cell.kind}\u0000index\u0000${cell.index}`;
}
export function formatDurationMillis(milliseconds, t) {
    if (milliseconds === null || !Number.isFinite(milliseconds))
        return '—';
    const integer = String(Math.round(milliseconds));
    return t('unit.milliseconds', {
        value: integer.replace(/\B(?=(\d{3})+(?!\d))/g, ','),
    });
}
export function formatElapsedSeconds(seconds, t) {
    return formatDurationMillis(seconds === null ? null : seconds * 1000, t);
}
