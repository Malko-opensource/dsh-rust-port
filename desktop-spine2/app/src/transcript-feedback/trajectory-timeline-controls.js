import { formatTimelineOffset } from "../client-modules/packages/client/ui-trajectory/src/client/timeline.js";
const MINIMUM_DRAG_PX = 3;
const MINIMUM_ZOOM_OPERATIONS = 4;
const EDGE_PAN_ZONE_FRACTION = 0.08;
const EDGE_PAN_STEP_FRACTION = 0.025;
const MAXIMUM_EDGE_PAN_PX = 32;
const TIMELINE_TOOLTIP_DELAY_MS = 500;
function assistantTimingDetail(metrics) {
    const start = metrics?.stepStartTime;
    const first = metrics?.firstTokenTime;
    const completed = metrics?.completedTime;
    if (metrics?.timingRecorded !== true
        || typeof start !== 'number'
        || typeof first !== 'number'
        || typeof completed !== 'number'
        || !Number.isFinite(start)
        || !Number.isFinite(first)
        || !Number.isFinite(completed)
        || first < start
        || completed < first)
        return {};
    return { ttftMs: first - start, decodingMs: completed - first };
}
function timelineRecordDetail(cell) {
    const durationMs = cell.timeSeconds === null || !Number.isFinite(cell.timeSeconds)
        ? undefined
        : Math.max(0, cell.timeSeconds * 1_000);
    const startedAt = cell.startedAt === null || !Number.isFinite(cell.startedAt)
        ? undefined
        : cell.startedAt;
    return {
        ...(durationMs === undefined ? {} : { durationMs }),
        ...(startedAt === undefined ? {} : { startedAt }),
        ...assistantTimingDetail(cell.assistantMetrics),
    };
}
function timelineKindLabel(kind, t) {
    switch (kind) {
        case 'system': return t('kind.system');
        case 'user': return t('kind.user');
        case 'context': return t('kind.context');
        case 'compacted': return t('kind.compacted');
        case 'message': return t('kind.assistant');
        case 'tool': return t('kind.tool');
        case 'subtool': return t('kind.subtool');
    }
}
function formatRecordedTime(timestamp) {
    return new Date(timestamp).toLocaleTimeString(undefined, {
        hour: '2-digit',
        minute: '2-digit',
        second: '2-digit',
        fractionalSecondDigits: 3,
    });
}
function timelineTooltipLabel(kind, detail, t) {
    const heading = timelineKindLabel(kind, t);
    if (detail === undefined)
        return heading;
    const duration = detail.durationMs === undefined
        ? null
        : t('timeline.total', { duration: formatTimelineOffset(detail.durationMs, t) });
    const range = detail.startedAt === undefined
        ? null
        : detail.durationMs === undefined
            ? t('timeline.started', { time: formatRecordedTime(detail.startedAt) })
            : `${formatRecordedTime(detail.startedAt)} → ${formatRecordedTime(detail.startedAt + detail.durationMs)}`;
    const segments = detail.ttftMs === undefined || detail.decodingMs === undefined
        ? null
        : t('timeline.ttftDecoding', {
            ttft: formatTimelineOffset(detail.ttftMs, t),
            decoding: formatTimelineOffset(detail.decodingMs, t),
        });
    const timing = [duration, segments].filter(value => value !== null).join(' · ');
    return [heading, range, timing].filter(value => value !== null && value !== '').join('\n');
}
function orderedRange(left, right) {
    return left <= right ? { start: left, end: right } : { start: right, end: left };
}
function clampFraction(value) {
    return Math.min(1, Math.max(0, value));
}
function centeredRange(center, width, minimum, maximum) {
    const clampedWidth = Math.min(maximum - minimum, Math.max(0, width));
    const start = Math.min(Math.max(center - clampedWidth / 2, minimum), maximum - clampedWidth);
    return { start, end: start + clampedWidth };
}
function rangeFraction(range, start, duration, minimum, maximum) {
    const bounded = orderedRange(Math.min(maximum, Math.max(minimum, range.start)), Math.min(maximum, Math.max(minimum, range.end)));
    return {
        start: (bounded.start - start) / duration,
        end: (bounded.end - start) / duration,
    };
}
function timelineDomain(model, viewport, hasEarlierRecords) {
    const fullDuration = Math.max(1, (model?.end ?? 0) - (model?.start ?? 0));
    const viewportDuration = Math.min(fullDuration, Math.max(1, (viewport?.end ?? 0) - (viewport?.start ?? 0)));
    const viewportStart = model === null || viewport === null
        ? model?.start ?? 0
        : Math.min(Math.max(viewport.start, model.start), model.end - viewportDuration);
    const domainDuration = viewport === null ? fullDuration : viewportDuration;
    const domainStart = viewport === null ? model?.start ?? 0 : viewportStart;
    const showsEarlierBoundary = hasEarlierRecords
        && model !== null
        && domainStart === model.start;
    return { fullDuration, domainDuration, domainStart, showsEarlierBoundary };
}
function timelineGestures({ model, mode, range, viewport, domainStart, domainDuration, fullDuration, dragRef, panRef, trackRef, setHover, setDraft, setPanning, setViewport, setAnimateViewport, onRecordSelect, onRecordFocus, onRangeChange }) {
    const onWheel = (event) => {
        event.preventDefault();
        const track = trackRef.current;
        if (track === null || model === null)
            return;
        setAnimateViewport(false);
        const rect = track.getBoundingClientRect();
        const anchorFraction = clampFraction((event.clientX - rect.left) / Math.max(1, rect.width));
        const nextDuration = Math.min(fullDuration, Math.max(Math.min(mode === 'sequence' ? MINIMUM_ZOOM_OPERATIONS : 20, fullDuration), domainDuration * Math.exp(event.deltaY * 0.0015)));
        if (nextDuration >= fullDuration * 0.999) {
            setViewport(null);
            return;
        }
        const anchorTime = domainStart + anchorFraction * domainDuration;
        const nextStart = Math.min(Math.max(anchorTime - anchorFraction * nextDuration, model.start), model.end - nextDuration);
        setViewport({ start: nextStart, end: nextStart + nextDuration });
    };
    if (model === null)
        return { onWheel };
    const minimumSelectionDuration = Math.min(domainDuration, fullDuration / model.spans.length);
    const fractionAt = (event) => {
        const rect = event.currentTarget.getBoundingClientRect();
        return clampFraction((event.clientX - rect.left) / Math.max(1, rect.width));
    };
    const recordIndexAt = (event) => {
        const value = event.target.closest?.('[data-timeline-record-index]')
            ?.dataset.timelineRecordIndex;
        if (value === undefined)
            return null;
        const index = Number(value);
        return Number.isFinite(index) ? index : null;
    };
    const commit = (nextRange) => {
        onRangeChange(nextRange);
    };
    const onPointerDown = (event) => {
        if (event.button === 2) {
            panRef.current = {
                anchorClientX: event.clientX,
                anchorStart: domainStart,
                moved: false,
                pannable: viewport !== null,
                pointerId: event.pointerId,
            };
            if (viewport !== null)
                setAnimateViewport(false);
            setPanning(true);
            if (typeof event.currentTarget.setPointerCapture === 'function') {
                event.currentTarget.setPointerCapture(event.pointerId);
            }
            return;
        }
        if (event.button !== 0)
            return;
        const anchor = fractionAt(event);
        const anchorTime = domainStart + anchor * domainDuration;
        const recordIndex = recordIndexAt(event);
        setHover({ fraction: anchor, recordIndex });
        dragRef.current = {
            pointerId: event.pointerId,
            anchorTime,
            anchorClientX: event.clientX,
            recordIndex,
        };
        if (typeof event.currentTarget.setPointerCapture === 'function') {
            event.currentTarget.setPointerCapture(event.pointerId);
        }
        setDraft({ start: anchorTime, end: anchorTime });
    };
    const onPointerMove = (event) => {
        const rect = event.currentTarget.getBoundingClientRect();
        const fraction = fractionAt(event);
        setHover({ fraction, recordIndex: recordIndexAt(event) });
        const pan = panRef.current;
        if (pan !== null && pan.pointerId === event.pointerId) {
            if (Math.abs(event.clientX - pan.anchorClientX) >= MINIMUM_DRAG_PX) {
                pan.moved = true;
            }
            if (!pan.pannable)
                return;
            const delta = (event.clientX - pan.anchorClientX) / Math.max(1, rect.width);
            const nextStart = Math.min(Math.max(pan.anchorStart - delta * domainDuration, model.start), model.end - domainDuration);
            setViewport({ start: nextStart, end: nextStart + domainDuration });
            return;
        }
        const drag = dragRef.current;
        if (drag === null || drag.pointerId !== event.pointerId)
            return;
        let nextDomainStart = domainStart;
        if (viewport !== null) {
            const localX = event.clientX - rect.left;
            const edgeWidth = Math.min(MAXIMUM_EDGE_PAN_PX, Math.max(1, rect.width * EDGE_PAN_ZONE_FRACTION));
            const direction = localX < edgeWidth
                ? -1
                : localX > rect.width - edgeWidth ? 1 : 0;
            if (direction !== 0) {
                const edgeDistance = direction < 0
                    ? edgeWidth - localX
                    : localX - (rect.width - edgeWidth);
                const strength = clampFraction(edgeDistance / edgeWidth);
                const desiredStart = domainStart
                    + direction * domainDuration * EDGE_PAN_STEP_FRACTION
                        * Math.max(0.2, strength);
                nextDomainStart = Math.min(Math.max(desiredStart, model.start), model.end - domainDuration);
                if (nextDomainStart !== domainStart) {
                    setAnimateViewport(false);
                    setViewport({
                        start: nextDomainStart,
                        end: nextDomainStart + domainDuration,
                    });
                }
            }
        }
        const pointTime = nextDomainStart + fraction * domainDuration;
        setDraft(orderedRange(drag.anchorTime, pointTime));
    };
    const onPointerEnd = (event) => {
        const pan = panRef.current;
        if (pan !== null && pan.pointerId === event.pointerId) {
            const moved = pan.moved
                || Math.abs(event.clientX - pan.anchorClientX) >= MINIMUM_DRAG_PX;
            panRef.current = null;
            setPanning(false);
            if (!moved)
                onRangeChange(null);
            return;
        }
        const drag = dragRef.current;
        if (drag === null || drag.pointerId !== event.pointerId)
            return;
        const pointFraction = fractionAt(event);
        const pointTime = domainStart + pointFraction * domainDuration;
        const selected = orderedRange(drag.anchorTime, pointTime);
        setHover({ fraction: pointFraction, recordIndex: recordIndexAt(event) });
        dragRef.current = null;
        setDraft(null);
        const click = Math.abs(event.clientX - drag.anchorClientX) < MINIMUM_DRAG_PX;
        const clickedSpan = click && drag.recordIndex !== null
            ? model.spans.find(span => span.index === drag.recordIndex)
            : undefined;
        if (clickedSpan !== undefined) {
            onRangeChange(null);
            onRecordSelect?.(clickedSpan.index);
            return;
        }
        const committedRange = selected.end - selected.start < minimumSelectionDuration
            ? centeredRange(click ? selected.start : (selected.start + selected.end) / 2, minimumSelectionDuration, model.start, model.end)
            : selected;
        commit(committedRange);
        if (click) {
            const timelinePoint = selected.start;
            const nearest = model.spans.reduce((candidate, span) => {
                const candidateDistance = timelinePoint < candidate.start
                    ? candidate.start - timelinePoint
                    : timelinePoint > candidate.end ? timelinePoint - candidate.end : 0;
                const spanDistance = timelinePoint < span.start
                    ? span.start - timelinePoint
                    : timelinePoint > span.end ? timelinePoint - span.end : 0;
                return spanDistance < candidateDistance ? span : candidate;
            });
            onRecordFocus?.(nearest.index);
        }
    };
    const onPointerCancel = () => {
        dragRef.current = null;
        panRef.current = null;
        setDraft(null);
        setHover(null);
        setPanning(false);
    };
    const onKeyDown = (event) => {
        if (event.key !== 'Escape' || range === null)
            return;
        event.preventDefault();
        onRangeChange(null);
    };
    return { onWheel, onPointerDown, onPointerMove, onPointerEnd, onPointerCancel, onKeyDown };
}
function reconcileRange(model, range, onRangeChange) {
    if (model !== null
        && range !== null
        && (range.end < model.start || range.start > model.end)) {
        onRangeChange(null);
    }
}
function reconcileModel(model, setViewport, setAnimateViewport) {
    if (model === null)
        return;
    setAnimateViewport(false);
    setViewport(current => current !== null && (current.end < model.start || current.start > model.end)
        ? null
        : current);
}
function revealSelection(model, selectedIndex, setViewport, setAnimateViewport) {
    if (model === null || selectedIndex === null)
        return;
    const selectedSpan = model.spans.find(span => span.index === selectedIndex);
    if (selectedSpan === undefined)
        return;
    setAnimateViewport(true);
    setViewport((current) => {
        if (current === null)
            return current;
        if (selectedSpan.end > current.start
            && selectedSpan.start < current.end)
            return current;
        const duration = Math.max(1, current.end - current.start);
        const desiredStart = selectedSpan.end <= current.start
            ? selectedSpan.start
            : selectedSpan.end - duration;
        const nextStart = Math.min(Math.max(desiredStart, model.start), Math.max(model.start, model.end - duration));
        if (nextStart === current.start)
            return current;
        return { start: nextStart, end: nextStart + duration };
    });
}
export { TIMELINE_TOOLTIP_DELAY_MS, timelineRecordDetail, timelineTooltipLabel, rangeFraction, timelineDomain, timelineGestures, reconcileRange, reconcileModel, revealSelection };
