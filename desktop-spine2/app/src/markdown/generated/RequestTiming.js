import { element, mounted, stateCell } from "../elements.svelte.js";
import { formatElapsedSeconds } from "../../client-modules/packages/client/ui-trajectory/src/client/trajectory-record.js";
import css from "../../ported/packages/client/ui-trajectory/src/client/TrajectoryTable.module.css";
function formatDurationMs(milliseconds, t) {
    if (milliseconds < 1_000)
        return t('unit.milliseconds', { value: Math.round(milliseconds) });
    return t('unit.seconds', {
        value: (milliseconds / 1_000).toFixed(milliseconds < 10_000 ? 2 : 1),
    });
}
function formatStartedAt(timestamp, t) {
    if (timestamp === null || !Number.isFinite(timestamp))
        return t('timing.notAvailable');
    const date = new Date(timestamp);
    const two = (value) => String(value).padStart(2, '0');
    const three = (value) => String(value).padStart(3, '0');
    const time = `${two(date.getHours())}:${two(date.getMinutes())}:${two(date.getSeconds())}.${three(date.getMilliseconds())}`;
    const day = `${date.getFullYear()}-${two(date.getMonth() + 1)}-${two(date.getDate())}`;
    return `${day} ${time}`;
}
function clickSelectsText(target) {
    const selection = window.getSelection();
    return selection !== null
        && !selection.isCollapsed
        && selection.rangeCount > 0
        && selection.getRangeAt(0).intersectsNode(target);
}
const StartedAtValue = mounted(({ timestamp, t }, readDelegate) => {
    const seat0 = stateCell(false);
    return ({ timestamp, t }) => {
        const [showUnix, setShowUnix] = seat0.read();
        if (timestamp === null || !Number.isFinite(timestamp))
            return element("dd", null, t('timing.notAvailable'));
        return (element("dd", null,
            element("button", { type: "button", className: css.timestampToggle, title: showUnix ? t('timing.showLocalTime') : t('timing.showUnixTimestamp'), onClick: (event) => {
                    if (clickSelectsText(event.currentTarget))
                        return;
                    setShowUnix(current => !current);
                } }, showUnix ? (timestamp / 1_000).toFixed(3) : formatStartedAt(timestamp, t))));
    };
});
function totalTime(metrics, t) {
    if (!metrics.timingRecorded)
        return t('timing.notRecorded');
    if (metrics.stepStartTime === null)
        return t('timing.stepStartUnavailable');
    if (metrics.completedTime === null)
        return t('status.pending');
    return formatDurationMs(Math.max(0, metrics.completedTime - metrics.stepStartTime), t);
}
function ttft(metrics, t) {
    if (!metrics.timingRecorded)
        return t('timing.notRecorded');
    if (metrics.stepStartTime === null)
        return t('timing.stepStartUnavailable');
    if (metrics.firstTokenTime === null)
        return t('timing.firstTokenUnavailable');
    return formatDurationMs(Math.max(0, metrics.firstTokenTime - metrics.stepStartTime), t);
}
function generationTime(metrics, t) {
    if (!metrics.timingRecorded || metrics.firstTokenTime === null)
        return t('timing.firstTokenUnavailable');
    if (metrics.completedTime === null)
        return t('status.pending');
    return formatDurationMs(Math.max(0, metrics.completedTime - metrics.firstTokenTime), t);
}
function throughput(metrics, t) {
    if (!metrics.usageProvided)
        return t('timing.usageUnavailable');
    if (metrics.outputTokens === null)
        return t('timing.outputTokensUnavailable');
    if (!metrics.timingRecorded || metrics.firstTokenTime === null)
        return t('timing.firstTokenUnavailable');
    if (metrics.completedTime === null)
        return t('status.pending');
    const generationSeconds = (metrics.completedTime - metrics.firstTokenTime) / 1_000;
    if (generationSeconds <= 0)
        return t('timing.durationTooShort');
    return t('unit.tokensPerSecond', {
        value: (metrics.outputTokens / generationSeconds).toFixed(1),
    });
}
function AssistantTimingPanel({ metrics, t, }) {
    return (element("dl", { className: css.overview },
        element("div", null,
            element("dt", null, t('timing.started')),
            element(StartedAtValue, { timestamp: metrics.stepStartTime, t: t })),
        element("div", null,
            element("dt", null, t('timing.totalDuration')),
            element("dd", null, totalTime(metrics, t))),
        element("div", null,
            element("dt", null, t('timing.ttft')),
            element("dd", null, ttft(metrics, t))),
        element("div", null,
            element("dt", null, t('timing.generation')),
            element("dd", null, generationTime(metrics, t))),
        element("div", null,
            element("dt", null, t('timing.throughput')),
            element("dd", null, throughput(metrics, t)))));
}
function RecordTiming({ record, preview = false, t, }) {
    return record.cell.kind === 'message' && record.cell.assistantMetrics !== undefined
        ? element(AssistantTimingPanel, { metrics: record.cell.assistantMetrics, t: t })
        : (element("dl", { className: css.overview },
            element("div", null,
                element("dt", null, t('timing.started')),
                element(StartedAtValue, { timestamp: record.cell.startedAt ?? null, t: t })),
            element("div", null,
                element("dt", null, t('timing.duration')),
                element("dd", null, formatElapsedSeconds(record.cell.timeSeconds, t))),
            !preview && (element("div", null,
                element("dt", null, t('timing.source')),
                element("dd", null, record.cell.timeSeconds === null ? t('timing.notAvailable') : t('timing.sessionTimestamps'))))));
}
export function RequestTiming({ assistant, anchor, request, preview = false, t, }) {
    if (assistant !== undefined)
        return element(RecordTiming, { record: assistant, preview: preview, t: t });
    if (request?.startedAt !== undefined) {
        const duration = request.completedAt === null || request.completedAt === undefined
            ? null
            : Math.max(0, (request.completedAt - request.startedAt) / 1000);
        return (element("dl", { className: css.overview },
            element("div", null,
                element("dt", null, t('timing.started')),
                element(StartedAtValue, { timestamp: request.startedAt, t: t })),
            element("div", null,
                element("dt", null, t('timing.duration')),
                element("dd", null, formatElapsedSeconds(duration, t))),
            !preview && (element("div", null,
                element("dt", null, t('timing.source')),
                element("dd", null, duration === null ? t('timing.sessionTimestampsRunning') : t('timing.sessionTimestamps'))))));
    }
    return (element("dl", { className: css.overview },
        element("div", null,
            element("dt", null, t('timing.started')),
            element(StartedAtValue, { timestamp: anchor?.cell.startedAt ?? null, t: t })),
        element("div", null,
            element("dt", null, t('timing.duration')),
            element("dd", null, formatElapsedSeconds(null, t)))));
}

export function requestTimingSelection(allRecords,selectedRequestInfo) {
  const selectedRequestRecords = selectedRequestInfo === undefined
        ? []
        : allRecords.filter(record => record.turn === selectedRequestInfo.turn
            && record.group === selectedRequestInfo.group);
  const selectedRequestAssistant = selectedRequestRecords.find(record => record.cell.kind === 'message' && record.cell.requestOnly !== true);
  const selectedRequestAnchor = selectedRequestAssistant ?? selectedRequestRecords[0];
  return {assistant:selectedRequestAssistant,anchor:selectedRequestAnchor};
}
