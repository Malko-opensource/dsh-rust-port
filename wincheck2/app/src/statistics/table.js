import { element, Fragment, mounted, memoCell, stateCell, widgetNames, svelteControl } from "../markdown/elements.svelte.js";
const { HoverCard, ImageLightbox } = widgetNames;
import { MarkdownText } from "../markdown/generated/MarkdownText.js";
import { DASH, barShare, formatChars, formatClock, formatDateTime, formatDateTimeShort, formatDateTimeMs, formatMs, formatPercent, formatStepClock, formatTokens, formatTokensDelta, formatTokensShort, formatTps } from "../ported/packages/experimental/client-ui-stats/src/client/stats-format.ts";
import { turnContext } from "./stats-aggregate.js";
import { isNumber } from "../client-modules/packages/experimental/client-ui-stats/src/client/stats-usage.js";
import { CALL_LIMIT } from "./stats-fold.js";
import css from "../ported/packages/experimental/client-ui-stats/src/client/stats.module.css";
const STEP_LIMIT = 24;
const LOAD_OLDER_THRESHOLD = 64;
const STEP_GAP_MIN_MS = 1_000;
const CODE_LINE_LIMIT = 400;
const DIFF_LINE_LIMIT = 300;
const IMAGE_PREVIEW_DELAY_MS = 200;
const COLUMNS = ['context', 'output', 'cache', 'ttft', 'model', 'tps', 'tool'];
const TOTAL_COLUMNS = COLUMNS.length + 4;
const TOOL_TONES = {
    read: 0,
    glob: 1,
    grep: 1,
    edit: 2,
    write: 2,
    apply_patch: 2,
    pwsh: 4,
    shell: 4,
    bash: 4,
    web_fetch: 5,
    web_search: 5,
    ask_user_question: 3,
    todo_write: 7,
    subagent: 5,
    subagent_fork: 5,
};
const TONE_CLASSES = [
    css.tone0, css.tone1, css.tone2, css.tone3,
    css.tone4, css.tone5, css.tone6, css.tone7,
];
function cx(...names) {
    return names.filter((name) => name !== undefined).join(' ');
}
const EMPTY_STEP_VIEW = {};
function toneIndex(name) {
    if (name === null)
        return 7;
    const fixed = TOOL_TONES[name];
    if (fixed !== undefined)
        return fixed;
    let hash = 0;
    for (let index = 0; index < name.length; index += 1) {
        hash = (hash * 31 + name.charCodeAt(index)) % 9973;
    }
    return hash % TONE_CLASSES.length;
}
function toneClass(name) {
    return TONE_CLASSES[toneIndex(name)];
}
function isTimeRunning(value) {
    return value.running && !isNumber(value.wall) && isNumber(value.startTime);
}
function totalSpan(value, now) {
    if (isNumber(value.wall))
        return value.wall;
    if (isNumber(value.startTime) && value.running)
        return Math.max(0, now - value.startTime);
    return null;
}
function defaultTurnOpen(mode, turnNumber, latestTurn) {
    if (mode === 'all')
        return true;
    if (mode === 'none')
        return false;
    return turnNumber === latestTurn;
}
function createViewState() {
    return { mode: 'newest', openTurns: {}, stepViews: {}, showTotals: false, showEvents: false, showContextDelta: false, contextMode: 'latest' };
}
function at(lines, index) {
    return lines[index];
}
function splitLines(text) {
    return text === '' ? [] : text.split('\n');
}
function textLines(text) {
    return splitLines(text).map(line => ({ sign: ' ', text: line }));
}
function prettyArguments(args) {
    try {
        const parsed = JSON.parse(args);
        return JSON.stringify(parsed, null, 2);
    }
    catch {
        return args;
    }
}
function lineDiff(before, after) {
    const left = splitLines(before ?? '');
    const right = splitLines(after ?? '');
    if (left.length > DIFF_LINE_LIMIT || right.length > DIFF_LINE_LIMIT) {
        return [
            ...left.map(text => ({ sign: '−', text })),
            ...right.map(text => ({ sign: '+', text })),
        ];
    }
    const width = right.length + 1;
    const table = new Map();
    let previousRow = 0;
    for (let row = 1; row <= left.length; row += 1) {
        let leftCell = 0;
        for (let column = 1; column <= right.length; column += 1) {
            const up = table.get(previousRow + column) ?? 0;
            const diagonal = table.get(previousRow + column - 1) ?? 0;
            const value = at(left, row - 1) === at(right, column - 1)
                ? diagonal + 1
                : Math.max(up, leftCell);
            table.set(row * width + column, value);
            leftCell = value;
        }
        previousRow = row * width;
    }
    const rows = [];
    let row = left.length;
    let column = right.length;
    while (row > 0 && column > 0) {
        const leftLine = at(left, row - 1);
        const rightLine = at(right, column - 1);
        if (leftLine === rightLine) {
            rows.push({ sign: ' ', text: leftLine });
            row -= 1;
            column -= 1;
        }
        else if ((table.get((row - 1) * width + column) ?? 0) >= (table.get(row * width + column - 1) ?? 0)) {
            rows.push({ sign: '−', text: leftLine });
            row -= 1;
        }
        else {
            rows.push({ sign: '+', text: rightLine });
            column -= 1;
        }
    }
    while (row > 0) {
        rows.push({ sign: '−', text: at(left, row - 1) });
        row -= 1;
    }
    while (column > 0) {
        rows.push({ sign: '+', text: at(right, column - 1) });
        column -= 1;
    }
    return rows.reverse();
}
function fileContentOf(text) {
    if (text === null)
        return null;
    const open = text.indexOf('<content>');
    const close = text.lastIndexOf('</content>');
    if (open < 0 || close < 0 || close < open)
        return null;
    const pathMatch = /<path>([\s\S]*?)<\/path>/.exec(text);
    const body = text.slice(open + '<content>'.length, close).replace(/^\n/, '');
    let path = null;
    if (pathMatch !== null) {
        path = (pathMatch[1] ?? '').trim();
    }
    return { path, body };
}
function lineClass(sign) {
    if (sign === '+')
        return css.diffAdd;
    if (sign === '−')
        return css.diffDel;
    return css.codeLine;
}
function codeBlock(lines, t, wrap) {
    const shown = lines.length > CODE_LINE_LIMIT ? lines.slice(0, CODE_LINE_LIMIT) : lines;
    return (element("pre", { className: wrap ? cx(css.code, css.codeWrap) : css.code },
        shown.map((line, index) => (element("span", { key: index, className: lineClass(line.sign) }, line.sign === ' ' ? line.text : `${line.sign} ${line.text}`))),
        shown.length < lines.length ? (element("span", { className: css.blockEmpty }, t('detail.lineCap', { shown: formatTokens(shown.length), total: formatTokens(lines.length) }))) : null));
}
function callBody(call, t, wrap, raw) {
    if (raw && call.args !== null) {
        return (element(Fragment, null,
            element("div", { className: css.blockSub }, t('detail.args')),
            codeBlock(textLines(prettyArguments(call.args)), t, true)));
    }
    const edited = call.name === 'edit' || call.name === 'write' || call.name === 'apply_patch';
    if (edited) {
        const rows = lineDiff(call.before, call.after);
        if (rows.length > 0) {
            return (element(Fragment, null,
                element("div", { className: css.blockSub }, t('detail.diff')),
                codeBlock(rows, t, wrap)));
        }
    }
    const file = call.name === 'read' ? fileContentOf(call.text) : null;
    if (file !== null) {
        const lines = file.body.split('\n').map(line => ({
            sign: ' ',
            text: line.replace(/^\s*\d+:\s?/, ''),
        }));
        return (element(Fragment, null,
            element("div", { className: css.blockSub },
                file.path ?? t('detail.file'),
                ` · ${t('detail.lines', { lines: formatTokens(lines.length) })}`),
            codeBlock(lines, t, wrap)));
    }
    if (call.text === null)
        return element("div", { className: css.blockEmpty }, t('detail.emptyBody'));
    return (element(Fragment, null,
        call.truncated ? (element("div", { className: css.blockSub }, t('detail.truncated', { chars: formatTokens(call.text.length) }))) : null,
        codeBlock(textLines(call.text), t, wrap)));
}
import { CopyButton as MountedControl_CopyButton } from "./controls.js";
const CopyButton = svelteControl(MountedControl_CopyButton);
function clipboardOf() {
    return navigator.clipboard;
}
function CallBlock({ call, t, wrap, raw, onToggleRaw }) {
    const meta = [];
    if (isNumber(call.chars))
        meta.push(t('detail.chars', { chars: formatTokens(call.chars) }));
    if (isNumber(call.lines))
        meta.push(t('detail.lines', { lines: formatTokens(call.lines) }));
    if (isNumber(call.ms))
        meta.push(formatMs(call.ms));
    const fallback = [call.before ?? '', call.after ?? ''].filter(part => part !== '').join('\n');
    const clipboardValue = raw && call.args !== null ? prettyArguments(call.args) : call.text ?? fallback;
    const clipboard = clipboardOf();
    return (element("div", { className: css.block },
        element("div", { className: css.blockHead },
            element("span", { className: cx(css.toolName, toneClass(call.name)) }, call.name ?? '?'),
            call.hint === null ? null : element("span", { className: css.blockHint }, ` ${call.hint}`),
            meta.length === 0 ? null : element("span", { className: css.blockMeta }, ` · ${meta.join(' · ')}`),
            call.error ? (element("span", { className: css.failPill, title: t('tool.failed.title', { count: 1 }) }, t('tool.failed', { count: 1 }))) : null,
            call.args === null ? null : (element("button", { type: "button", className: raw ? css.chipOn : css.chip, title: t('detail.raw.title'), "aria-pressed": raw, onClick: (event) => {
                    event.stopPropagation();
                    onToggleRaw();
                } }, '{}')),
            clipboardValue === '' || clipboard === undefined
                ? null
                : element(CopyButton, { clipboard: clipboard, clipboardValue: clipboardValue, t: t })),
        callBody(call, t, wrap, raw)));
}
function scopeMarkers(value, t) {
    return (element(Fragment, null,
        value.running ? element("span", { className: css.stateRunning }, t('state.running')) : null,
        !value.running && value.interrupted
            ? element("span", { className: css.stateWarn }, t('state.interrupted'))
            : null,
        !value.running && !value.interrupted && value.aborted
            ? (element("span", { className: css.stateMuted, title: t('state.aborted.title') }, t('state.aborted')))
            : null,
        value.retries > 0
            ? element("span", { className: css.stateWarn }, t('did.retry', { count: value.retries }))
            : null,
        isNumber(value.cacheHit) && value.cacheHit < 0.5
            ? (element("span", { className: css.stateWarn, title: t('state.cacheMiss.title') }, t('state.cacheMiss')))
            : null));
}
function ToolPill({ item, t }) {
    return (element("span", { className: css.pill, title: t('did.title', { calls: item.count, tools: item.name }) },
        element("span", { className: cx(css.dot, toneClass(item.name)) }),
        `${item.name} ×${item.count}`));
}
function MixBar({ tools }) {
    return (element("div", { className: css.mix }, tools.map(item => (element("span", { key: item.name, className: cx(css.mixSegment, toneClass(item.name)), style: { flexGrow: item.count } })))));
}
function toolStat(name, calls, t) {
    if (name === 'read') {
        const lines = calls.reduce((sum, call) => sum + (isNumber(call.lines) ? call.lines : 0), 0);
        if (lines <= 0)
            return null;
        return element("span", { className: css.didStat }, ` ${t('did.lines', { lines: formatTokens(lines) })}`);
    }
    if (name === 'edit' || name === 'write' || name === 'apply_patch') {
        const added = calls.reduce((sum, call) => sum + (isNumber(call.added) ? call.added : 0), 0);
        const removed = calls.reduce((sum, call) => sum + (isNumber(call.removed) ? call.removed : 0), 0);
        if (added === 0 && removed === 0)
            return null;
        return (element("span", { className: css.didStat },
            ' ',
            added > 0 ? (element("span", { className: css.added }, `+${formatTokens(added)}${removed > 0 ? '' : ` ${t('did.lines.unit')}`}`)) : null,
            added > 0 && removed > 0 ? ' ' : null,
            removed > 0 ? (element("span", { className: css.removed }, `−${formatTokens(removed)}${added > 0 ? '' : ` ${t('did.lines.unit')}`}`)) : null));
    }
    const chars = calls.reduce((sum, call) => sum + (isNumber(call.chars) ? call.chars : 0), 0);
    return chars > 0
        ? element("span", { className: css.didStat }, ` ${t('did.chars', { chars: formatChars(chars) })}`)
        : null;
}
function callGroups(calls) {
    const groups = new Map();
    for (const call of calls) {
        const key = `${call.name ?? ''}\u0000${call.hint ?? ''}`;
        const group = groups.get(key);
        if (group === undefined) {
            groups.set(key, { key, name: call.name, hint: call.hint, calls: [call] });
        }
        else {
            group.calls.push(call);
        }
    }
    return [...groups.values()];
}
function stepGaps(turn) {
    const gaps = new Map();
    let previousEnd = null;
    for (const step of turn.steps) {
        const startTime = step.startTime;
        if (isNumber(previousEnd) && isNumber(startTime) && startTime > previousEnd) {
            gaps.set(step.step, startTime - previousEnd);
        }
        if (isNumber(step.endTime))
            previousEnd = step.endTime;
    }
    return gaps;
}
function contextDeltas(turn) {
    const deltas = new Map();
    let previous = null;
    for (const step of turn.steps) {
        if (!isNumber(step.context))
            continue;
        if (isNumber(previous) && step.context !== previous)
            deltas.set(step.step, step.context - previous);
        previous = step.context;
    }
    return deltas;
}
function stepsOf(turn, state) {
    const filter = state.filter ?? null;
    const pool = filter === null
        ? turn.steps
        : turn.steps.filter(step => step.tools.some(item => item.name === filter));
    const shown = state.mode === 'all' ? pool : pool.slice(-STEP_LIMIT);
    return { pool, shown };
}
function metricCell(value, format, t, pending) {
    if (!isNumber(value))
        return { text: DASH, title: t('unknown') };
    const text = format(value);
    if (pending === undefined || pending <= 0)
        return { text, title: '' };
    return { text: `≥ ${text}`, title: t('partial', { count: pending }) };
}
const COLUMN_READ = {
    context: value => value.context,
    output: value => value.output,
    cache: value => value.cacheHit,
    ttft: value => value.ttft,
    model: value => value.model,
    tps: value => value.tps,
    tool: value => value.tool,
};
const COLUMN_FORMAT = {
    context: formatTokensShort,
    output: formatTokensShort,
    cache: formatPercent,
    ttft: formatMs,
    model: formatMs,
    tps: formatTps,
    tool: formatMs,
};
const COLUMN_PARTIAL = {
    ttft: value => value.ttftPending,
    model: value => value.modelPending,
    tool: value => value.toolPending,
};
const COLUMN_DETAIL = {
    cache: (value, t) => {
        if (!isNumber(value.cacheHit))
            return '';
        if (!isNumber(value.cacheRead) && !isNumber(value.cacheWrite))
            return t('column.cache.title');
        const read = value.cacheRead ?? 0;
        const write = value.cacheWrite ?? 0;
        const context = isNumber(value.cacheContext)
            ? value.cacheContext
            : isNumber(value.context) ? value.context : read + write;
        const input = Math.max(0, context - read - write);
        return t('cache.detail', {
            read: formatTokens(read),
            input: formatTokens(input),
            write: formatTokens(write),
        });
    },
};
function metricsCells(value, t) {
    return COLUMNS.map((name) => {
        const partial = COLUMN_PARTIAL[name];
        const cell = metricCell(COLUMN_READ[name](value), COLUMN_FORMAT[name], t, partial === undefined ? undefined : partial(value));
        const detail = COLUMN_DETAIL[name];
        if (detail === undefined)
            return { name, ...cell };
        const title = detail(value, t);
        return { name, text: cell.text, title: title === '' ? cell.title : title };
    });
}
function MetricCells({ cells, className }) {
    return (element(Fragment, null, cells.slice(1).map(cell => (element("td", { key: cell.name, className: className, title: cell.title === '' ? undefined : cell.title }, cell.text)))));
}
function ContextCell({ value, className, delta = null }) {
    return (element("td", { className: className },
        element("span", { className: css.num }, formatTokensShort(value)),
        isNumber(delta) && delta !== 0
            ? (element("span", { className: cx(css.numDelta, delta > 0 ? css.deltaUp : css.deltaDown) }, formatTokensDelta(delta)))
            : null));
}
function TimeCell({ value, scale, gap, className, trackClass, now, t }) {
    const total = totalSpan(value, now);
    if (total === null || total <= 0) {
        return (element("td", { className: className, title: t('unknown') },
            element("span", { className: css.timeValue }, DASH)));
    }
    const running = isTimeRunning(value);
    const ttft = isNumber(value.ttft) ? Math.min(value.ttft, total) : 0;
    const model = isNumber(value.model) ? Math.min(value.model, total) : ttft;
    const toolSpan = isNumber(value.toolWall) ? value.toolWall : value.tool;
    const tool = isNumber(toolSpan) ? Math.min(toolSpan, total) : 0;
    const decode = Math.max(0, model - ttft);
    const rest = Math.max(0, total - model - tool);
    const share = barShare(total, scale);
    const segments = [];
    if (ttft > 0) {
        segments.push(element("span", { key: "ttft", className: cx(css.barSegment, css.barTtft), style: { flexGrow: ttft } }));
    }
    if (decode > 0) {
        segments.push(element("span", { key: "decode", className: cx(css.barSegment, css.barDecode), style: { flexGrow: decode } }));
    }
    if (tool > 0) {
        segments.push(element("span", { key: "tool", className: cx(css.barSegment, css.barTool), style: { flexGrow: tool } }));
    }
    if (rest > 0) {
        segments.push(element("span", { key: "rest", className: cx(css.barSegment, css.barRest), style: { flexGrow: rest } }));
    }
    const parts = [
        t('bar.ttft', { value: formatMs(ttft) }),
        t('bar.gen', { value: formatMs(decode) }),
        t('bar.tool', { value: formatMs(tool) }),
        t('bar.rest', { value: formatMs(rest) }),
        t('bar.wall', { value: formatMs(total) }),
    ];
    if (isNumber(value.startTime)) {
        parts.unshift(t('bar.start', { clock: formatClock(value.startTime) }));
    }
    if (gap !== undefined && gap > 0)
        parts.push(t('bar.gap', { value: formatMs(gap) }));
    if (running)
        parts.push(t('bar.running'));
    return (element("td", { className: className, title: parts.join(' · ') },
        element("div", { className: css.timeWrap },
            element("div", { className: trackClass },
                element("div", { className: css.barFill, style: { width: `${Math.round(share * 100)}%` } }, segments)),
            element("span", { className: running ? css.timeRunning : css.timeValue }, running ? `≥ ${formatMs(total)}` : formatMs(total)))));
}
function TotalsRow({ totals, full, t, now }) {
    const cells = metricsCells(totals, t);
    const value = {
        running: false,
        startTime: null,
        wall: totals.wall,
        ttft: totals.ttft,
        model: totals.model,
        tool: totals.tool,
        toolWall: totals.toolWall,
    };
    return (element("tr", { className: css.totalsRow, title: full ? t('totals.full.title') : t('totals.window.title') },
        element("td", { colSpan: 2, className: css.totalsLabel },
            element("span", { className: css.totalsTitle }, full ? t('totals.full') : t('totals.window')),
            element("span", { className: css.totalsMeta }, ` · ${t('summary', { turns: totals.turnCount, steps: totals.stepCount })}`)),
        element("td", { className: css.turnMetric }),
        element(ContextCell, { value: totals.context, className: css.turnMetric }),
        element(MetricCells, { cells: cells, className: css.turnMetric }),
        element(TimeCell, { value: value, scale: totals.wall ?? 0, gap: undefined, className: css.turnMetric, trackClass: css.barTurn, now: now, t: t })));
}
function imageName(attachment, index, count, t) {
    return attachment.name ?? t('imagePreview.alt', { index, count });
}
import { Thumbnail as MountedControl_Thumbnail } from "./controls.js";
const Thumbnail = svelteControl(MountedControl_Thumbnail);
function PromptImageThumb(props) { return element(Thumbnail, { ...props, render: renderThumbnail, load: subscribeThumbnail }); }
function subscribeThumbnail(attachment, loadImage, setImage) {
    return (() => {
        let live = true;
        void loadImage(attachment).then((src) => {
            if (live)
                setImage({ status: 'ready', src });
        }, () => {
            if (live)
                setImage({ status: 'failed' });
        });
        return () => { live = false; };
    })();
}
function renderThumbnail({ attachment, index, count, loadImage, t, onOpen, }, image, setImage, setAttempt) {
    if (image.status === 'ready') {
        const name = imageName(attachment, index, count, t);
        return (element("button", { type: "button", className: css.imageThumb, "aria-label": t('imagePreview.open', { index, count }), title: t('imagePreview.open', { index, count }), onClick: (event) => {
                event.stopPropagation();
                onOpen({ src: image.src, alt: name });
            } },
            element("img", { src: image.src, alt: name })));
    }
    return (element("span", { className: css.imageThumbStatus, "data-state": image.status },
        element("span", null, image.status === 'loading' ? t('imagePreview.loading') : t('imagePreview.failed')),
        image.status === 'failed' ? (element("button", { type: "button", className: css.chip, onClick: (event) => {
                event.stopPropagation();
                setImage({ status: 'loading' });
                setAttempt(value => value + 1);
            } }, t('imagePreview.retry'))) : null));
}
const ImagePromptPill = mounted(({ first, images, loadImage, t }, readDelegate) => {
    const seat0 = stateCell(null);
    const seat1 = stateCell('idle');
    const seat2 = memoCell();
    return ({ first, images, loadImage, t }) => {
        const [lightbox, setLightbox] = seat0.read();
        const [status, setStatus] = seat1.read();
        const count = images.length;
        const closeLightbox = seat2([], () => () => { setLightbox(null); });
        const label = status === 'idle'
            ? t('turn.images', { count })
            : status === 'loading' ? t('imagePreview.loading') : t('imagePreview.failed');
        const preview = (element("div", { className: css.imagePreview, role: "group", "aria-label": t('imagePreview.dialog'), "data-single": count === 1 || undefined }, images.map((attachment, offset) => (element(PromptImageThumb, { key: `${attachment.attachmentId}:${offset}`, attachment: attachment, index: offset + 1, count: count, loadImage: loadImage, t: t, onOpen: setLightbox })))));
        return (element(Fragment, null,
            element(HoverCard, { inline: true, openDelayMs: IMAGE_PREVIEW_DELAY_MS, anchor: (element("button", { type: "button", className: cx(css.triggerPill, css.imagePill), "data-state": status, title: t('imagePreview.hint'), onClick: (event) => {
                        event.stopPropagation();
                        setStatus('loading');
                        void loadImage(first).then((src) => {
                            setStatus('idle');
                            setLightbox({ src, alt: imageName(first, 1, count, t) });
                        }, () => { setStatus('failed'); });
                    } }, label)), content: preview }),
            lightbox === null ? null : (element("span", { onClick: (event) => { event.stopPropagation(); } },
                element(ImageLightbox, { src: lightbox.src, alt: lightbox.alt, labels: { dialog: t('imagePreview.dialog'), close: t('imagePreview.close') }, onClose: closeLightbox })))));
    };
});
function PromptCell({ turn, t, className, loadImage }) {
    const images = turn.promptImages;
    const first = images[0];
    const pill = first === undefined
        ? null
        : element(ImagePromptPill, { first: first, images: images, loadImage: loadImage, t: t });
    const source = turn.promptSource;
    if (source !== null && source !== 'user') {
        const raw = turn.prompt ?? '';
        const base = triggerLabelOf(raw, source, t);
        const sender = turn.promptSender;
        const label = sender === null ? base : `${base} · ${sender}`;
        const text = triggerBodyOf(raw);
        return (element("td", { className: className, title: raw === '' ? label : raw },
            element("span", { className: css.promptClip },
                element("span", { className: css.triggerPill }, label),
                pill,
                text === '' ? null : element("span", { className: css.promptText }, text))));
    }
    if (turn.prompt === null || turn.prompt === '') {
        if (first === undefined)
            return element("td", { className: className });
        return (element("td", { className: className, title: t('turn.images', { count: images.length }) }, pill));
    }
    return (element("td", { className: className, title: turn.prompt },
        element("span", { className: css.promptText }, turn.prompt),
        pill));
}
const TEAM_FRAME = /^Team message from /u;
const AGENT_FRAME = /^Agent \S+ sent a message:/u;
const SUBAGENT_FRAME = /^Background subagent \S+ finished/u;
function triggerLabelOf(text, source, t) {
    if (TEAM_FRAME.test(text))
        return t('trigger.team-message');
    if (source === 'subagent-settled' && SUBAGENT_FRAME.test(text))
        return t('trigger.subagent-settled');
    if (source === 'agent-message' && AGENT_FRAME.test(text))
        return t('trigger.agent-message');
    return triggerLabel(source, t);
}
function triggerBodyOf(text) {
    return text
        .replace(/^Team message from [^:]+:\s*/u, '')
        .replace(/^Agent \S+ sent a message:\s*/u, '')
        .replace(/^Background subagent \S+ finished\s*/u, '');
}
function triggerLabel(source, t) {
    switch (source) {
        case 'agent-message': return t('trigger.agent-message');
        case 'team-message': return t('trigger.team-message');
        case 'subagent-settled': return t('trigger.subagent-settled');
        case 'schedule': return t('trigger.schedule');
        case 'webhook': return t('trigger.webhook');
        case 'tool-jobs': return t('trigger.tool-jobs');
        case 'cordis-host-runner': return t('trigger.cordis-host-runner');
        case 'goal': return t('trigger.goal');
        case 'runtime-context':
        case 'time-context': return t('trigger.context');
        default: return t('trigger.other');
    }
}
function answerPreview(answer) {
    if (answer === null)
        return null;
    const line = answer.split('\n').find(part => part.trim() !== '') ?? '';
    if (line.trim() === '')
        return null;
    return element("span", { className: css.answerPreview, title: answer }, ` · ${line.trim()}`);
}
function stepDidCell(step, t) {
    const nodes = [];
    if (step.toolErrors > 0) {
        nodes.push(element("span", { key: "failed", className: css.failPill, title: t('tool.failed.title', { count: step.toolErrors }) }, t('tool.failed', { count: step.toolErrors })));
    }
    if (step.tools.length === 0) {
        const label = step.running ? t('did.working') : step.aborted ? t('did.aborted') : t('did.answer');
        nodes.push(element("span", { key: "text" }, label));
        nodes.push(element(Fragment, { key: "answer" }, answerPreview(step.answer)));
        return (element("td", { className: css.stepDid },
            element("span", { className: css.didClip }, nodes)));
    }
    const groups = callGroups(step.calls);
    const shown = groups.slice(0, 3);
    let shownCalls = 0;
    shown.forEach((group, index) => {
        shownCalls += group.calls.length;
        if (index > 0)
            nodes.push(element("span", { key: `sep:${group.key}`, className: css.didSep }, "\u00B7"));
        nodes.push(element("span", { key: `name:${group.key}`, className: cx(css.toolName, toneClass(group.name)) }, group.name ?? '?'));
        if (group.calls.length > 1) {
            nodes.push(element("span", { key: `count:${group.key}`, className: css.countBadge }, `×${group.calls.length}`));
        }
        if (group.hint !== null) {
            nodes.push(element("span", { key: `hint:${group.key}`, className: css.didHint }, ` ${group.hint}`));
        }
        if (group.name !== null) {
            nodes.push(element(Fragment, { key: `stat:${group.key}` }, toolStat(group.name, group.calls, t)));
        }
    });
    const totalCalls = step.tools.reduce((sum, item) => sum + item.count, 0);
    if (totalCalls > shownCalls) {
        nodes.push(element("span", { key: "more", className: css.didHint }, ` ${t('did.rest', { count: totalCalls - shownCalls })}`));
    }
    return (element("td", { className: css.stepDid },
        element("span", { className: css.didClip }, nodes)));
}
function turnDidCell(turn, t) {
    if (turn.tools.length === 0) {
        const label = turn.running ? t('did.working') : turn.aborted ? t('did.aborted') : t('did.answer');
        return (element("td", { className: css.turnDid, title: turn.answer ?? undefined },
            element("span", { className: css.didClip },
                label,
                answerPreview(turn.answer))));
    }
    const totalCalls = turn.tools.reduce((sum, item) => sum + item.count, 0);
    const shown = turn.tools.slice(0, 3);
    const title = t('did.title', {
        calls: totalCalls,
        tools: turn.tools.map(item => `${item.name} ×${item.count}`).join(' · '),
    });
    return (element("td", { className: css.turnDid, title: title },
        element("div", { className: css.pills },
            turn.toolErrors > 0 ? (element("span", { className: css.failPill, title: t('tool.failed.title', { count: turn.toolErrors }) }, t('tool.failed', { count: turn.toolErrors }))) : null,
            shown.map(item => element(ToolPill, { key: item.name, item: item, t: t })),
            turn.tools.length > shown.length ? (element("span", { className: cx(css.pill, css.pillMuted) }, t('did.more', { count: turn.tools.length - shown.length }))) : null,
            turn.toolOutput > 0 ? (element("span", { className: cx(css.pill, css.pillMuted), title: t('did.total', { chars: formatTokens(turn.toolOutput) }) }, t('did.output', { chars: formatChars(turn.toolOutput) }))) : null),
        element(MixBar, { tools: turn.tools })));
}
const AnswerBody = mounted(({ text, t }, readDelegate) => {
    const seat0 = memoCell();
    return ({ text, t }) => {
        const labels = seat0([t], () => ({
            code: {
                copyLabel: t('detail.copy'),
                copiedLabel: t('detail.copied'),
                toolbarLabels: {
                    codeLabel: t('detail.code.title'),
                    wrapLabel: t('detail.code.wrap'),
                    unwrapLabel: t('detail.code.unwrap'),
                },
            },
            footnotes: t('detail.footnotes'),
        }));
        return element("div", { className: css.answerBody },
            element(MarkdownText, { text: text, labels: labels, variant: "compact" }));
    };
});
function stepDetailRow(step, t, state, onControl) {
    const calls = step.calls;
    const total = calls.reduce((sum, call) => sum + (isNumber(call.chars) ? call.chars : 0), 0);
    const wrap = state.wrap ?? false;
    const raw = state.raw ?? {};
    const allCalls = step.tools.length > 0
        ? step.tools.reduce((sum, item) => sum + item.count, 0)
        : calls.length;
    const hidden = Math.max(0, allCalls - calls.length);
    const answerBody = step.answerBody ?? null;
    const hasCalls = calls.length > 0 || hidden > 0;
    return (element("tr", { key: `detail:${step.turn}:${step.step}` },
        element("td", { colSpan: TOTAL_COLUMNS, className: css.detailCell },
            answerBody === null
                ? null
                : (element("section", { className: css.answerSection },
                    element("div", { className: css.detailHead },
                        element("span", { className: css.detailTitle }, t('detail.answer')),
                        element("span", { className: css.blockMeta }, ` · ${t('detail.chars', { chars: formatTokens(answerBody.length) })}`)),
                    element(AnswerBody, { text: answerBody, t: t }),
                    step.answerTruncated
                        ? element("div", { className: css.blockEmpty }, t('detail.answer.truncated'))
                        : null)),
            hasCalls
                ? (element(Fragment, null,
                    element("div", { className: css.detailHead },
                        element("span", { className: css.detailTitle }, t('detail.calls', { count: allCalls })),
                        total > 0
                            ? element("span", { className: css.blockMeta }, ` · ${t('detail.chars', { chars: formatTokens(total) })}`)
                            : null,
                        element("span", { className: css.detailActions },
                            element("button", { type: "button", className: wrap ? css.chipOn : css.chip, title: t('detail.wrap.title'), "aria-pressed": wrap, onClick: () => { onControl({ wrap: !wrap }); } }, t('detail.wrap')))),
                    calls.map(call => (element(CallBlock, { key: call.callId, call: call, t: t, wrap: wrap, raw: raw[call.callId] === true, onToggleRaw: () => { onControl({ raw: { ...raw, [call.callId]: raw[call.callId] !== true } }); } }))),
                    hidden > 0
                        ? element("div", { className: css.blockEmpty }, t('detail.hidden', { count: hidden, limit: CALL_LIMIT }))
                        : null))
                : null)));
}
function moreRows(turn, t, state, onControl) {
    const total = turn.steps.length;
    const filter = state.filter ?? null;
    if (total <= STEP_LIMIT && filter === null)
        return null;
    const { pool, shown } = stepsOf(turn, state);
    const parts = [
        element("span", { key: "total", className: css.moreText }, t('steps.total', { total })),
    ];
    turn.tools.forEach((item) => {
        parts.push(element("button", { key: `tool:${item.name}`, type: "button", className: filter === item.name ? css.chipOn : css.chip, title: t('steps.filter', { tool: item.name }), "aria-pressed": filter === item.name, onClick: () => { onControl({ filter: filter === item.name ? null : item.name }); } },
            element("span", { className: cx(css.dot, toneClass(item.name)) }),
            `${item.name} ×${item.count}`));
    });
    if (filter !== null) {
        parts.push(element("span", { key: "matched", className: css.moreText }, t('steps.matched', { count: pool.length, tool: filter })));
        parts.push(element("button", { key: "clear", type: "button", className: css.button, onClick: () => { onControl({ filter: null }); } }, t('steps.clear')));
    }
    if (state.mode === 'all' && pool.length > STEP_LIMIT) {
        parts.push(element("button", { key: "tail", type: "button", className: css.button, onClick: () => { onControl({ mode: 'tail' }); } }, t('steps.tail', { limit: STEP_LIMIT })));
    }
    else if (shown.length < pool.length) {
        parts.push(element("button", { key: "all", type: "button", className: css.button, onClick: () => { onControl({ mode: 'all' }); } }, t('steps.all', { total: pool.length })));
    }
    return (element("tr", { key: `more:${turn.turn}` },
        element("td", { colSpan: TOTAL_COLUMNS, className: css.moreCell }, parts)));
}
function eventLabel(kind, t) {
    switch (kind) {
        case 'request-header': return t('event.request-header');
        case 'system-prompt': return t('event.system-prompt');
        case 'tool-set': return t('event.tool-set');
        case 'context-prune': return t('event.context-prune');
        case 'request-context': return t('event.request-context');
        case 'model-retry': return t('event.model-retry');
        case 'model-attempt': return t('event.model-attempt');
        case 'context-refresh': return t('event.context-refresh');
        case 'approval': return t('event.approval');
        default: return '';
    }
}
function eventReason(reason, t) {
    switch (reason) {
        case 'initial': return t('event.reason.initial');
        case 'resume': return t('event.reason.resume');
        case 'change': return t('event.reason.change');
        case 'series': return t('event.reason.series');
        default: return reason ?? '';
    }
}
function eventAction(action, t) {
    switch (action) {
        case 'append': return t('event.system.append');
        case 'replace': return t('event.system.replace');
        case 'clear': return t('event.system.clear');
        default: return '';
    }
}
function eventSource(source, t) {
    switch (source) {
        case 'runtime-context': return t('event.source.runtime');
        case 'time-context': return t('event.source.time');
        default: return source ?? '';
    }
}
function eventApproval(status, t) {
    switch (status) {
        case 'asked': return t('event.approval.asked');
        case 'allowed-once': return t('event.approval.allowed');
        case 'rejected': return t('event.approval.rejected');
        case 'cancelled': return t('event.approval.cancelled');
        case 'unavailable': return t('event.approval.unavailable');
        default: return status ?? '';
    }
}
function eventDetail(event, t) {
    switch (event.kind) {
        case 'request-header': {
            const detail = t('event.header.detail', {
                reason: eventReason(event.reason, t),
                tools: String(event.toolCount ?? 0),
            });
            return event.series ? `${detail} · ${t('event.series')}` : detail;
        }
        case 'system-prompt':
            return t('event.system.detail', {
                action: eventAction(event.surfaceOp, t),
                chars: formatChars(event.chars),
            });
        case 'tool-set': {
            const parts = [];
            if (event.added.length > 0)
                parts.push(t('event.tools.added', { tools: event.added.join(', ') }));
            if (event.removed.length > 0)
                parts.push(t('event.tools.removed', { tools: event.removed.join(', ') }));
            return parts.join(' · ');
        }
        case 'context-prune':
            return t('event.prune.detail', { tokens: formatTokens(event.shadowedTokens) });
        case 'request-context':
            return t('event.context.detail', {
                provider: event.provider ?? '',
                model: event.model ?? '',
                mode: event.status ?? '',
            });
        case 'model-retry':
            return t('event.retry.detail', {
                retry: String(event.retry ?? 0),
                delay: formatMs(event.delayMs),
            });
        case 'model-attempt':
            return t('event.attempt.detail');
        case 'context-refresh':
            return t('event.refresh.detail', {
                source: eventSource(event.status, t),
                chars: formatChars(event.chars),
            });
        case 'approval':
            return t('event.approval.detail', {
                status: eventApproval(event.status, t),
                tool: event.label ?? '',
            });
    }
}
function eventRow(event, t) {
    const metrics = {
        context: null,
        output: null,
        cacheHit: null,
        ttft: null,
        model: null,
        tps: null,
        tool: null,
        cacheRead: null,
        cacheWrite: null,
    };
    const detail = eventDetail(event, t);
    const side = event.provider !== null && event.model !== null
        ? `${event.provider} / ${event.model}`
        : event.kind === 'system-prompt'
            ? eventAction(event.surfaceOp, t)
            : event.kind === 'tool-set'
                ? t('event.tool-set')
                : event.kind === 'context-refresh'
                    ? eventSource(event.status, t)
                    : event.kind === 'approval' ? eventApproval(event.status, t) : '';
    const title = event.error === null ? t('event.title') : `${t('event.title')}\n${event.error}`;
    return (element("tr", { className: css.eventRow, title: title },
        element("td", { className: css.stepCell },
            element("span", { className: css.rowTagWhen },
                element("span", { className: css.compactionTag }, eventLabel(event.kind, t)),
                element("span", { className: css.stepClock }, formatClock(event.time)))),
        element("td", { className: css.promptCell },
            element("span", { className: css.stepWhen }, side)),
        element("td", { className: css.stepDid }, detail),
        element(ContextCell, { value: null, className: css.stepMetric }),
        element(MetricCells, { cells: metricsCells(metrics, t), className: css.stepMetric }),
        element("td", { className: css.stepMetric, title: t('event.title') }, DASH)));
}
function compactionRow(compaction, t, now, scale) {
    const metrics = {
        context: compaction.context,
        output: compaction.output,
        cacheHit: compaction.cacheHit,
        ttft: null,
        model: null,
        tps: null,
        tool: null,
        cacheRead: compaction.cacheRead,
        cacheWrite: compaction.cacheWrite,
    };
    const cells = metricsCells(metrics, t);
    const value = {
        running: compaction.running,
        startTime: compaction.startTime,
        wall: compaction.wall,
        ttft: null,
        model: null,
        tool: null,
        toolWall: null,
    };
    const range = `${formatClock(compaction.startTime)}${compaction.endTime === null ? '' : `–${formatClock(compaction.endTime)}`}`;
    const parts = [];
    if (compaction.shadowedTokens !== null) {
        parts.push(t('compaction.shadowed', { tokens: formatTokens(compaction.shadowedTokens) }));
    }
    if (compaction.summaryChars !== null) {
        parts.push(t('compaction.summary', { chars: formatChars(compaction.summaryChars) }));
    }
    if (parts.length === 0)
        parts.push(t('compaction.running'));
    const model = compaction.provider !== null && compaction.model !== null
        ? `${compaction.provider} / ${compaction.model}`
        : t('compaction.running');
    return (element("tr", { className: css.compactionRow, title: t('compaction.title') },
        element("td", { className: css.stepCell },
            element("span", { className: css.rowTagWhen },
                element("span", { className: css.compactionTag }, t('compaction.label')),
                element("span", { className: css.stepClock }, range))),
        element("td", { className: cx(css.promptCell, css.stepWhen), title: model }, model),
        element("td", { className: css.stepDid }, parts.join(' · ')),
        element(ContextCell, { value: compaction.context, className: css.stepMetric }),
        element(MetricCells, { cells: cells, className: css.stepMetric }),
        element(TimeCell, { value: value, scale: Math.max(scale, compaction.wall ?? 0), gap: undefined, className: css.stepMetric, trackClass: css.barStep, now: now, t: t })));
}
function stepRows(options) {
    const { turn, t, now, state, showEvents, showContextDelta, onToggleDetail, onControl } = options;
    const gaps = stepGaps(turn);
    const deltas = showContextDelta ? contextDeltas(turn) : null;
    const open = state.open ?? {};
    const stepScale = turn.steps.reduce((max, step) => {
        const span = totalSpan(step, now);
        return span !== null && span > max ? span : max;
    }, 0);
    const { shown } = stepsOf(turn, state);
    const compactions = showEvents ? turn.compactions : [];
    const events = showEvents ? turn.events : [];
    let nextCompaction = 0;
    let nextEvent = 0;
    const rows = [];
    const emitCompactionsUntil = (startTime) => {
        while (nextCompaction < compactions.length) {
            const compaction = compactions[nextCompaction];
            if (compaction === undefined || compaction.startTime > (startTime ?? Number.POSITIVE_INFINITY))
                break;
            rows.push(compactionRow(compaction, t, now, stepScale));
            nextCompaction += 1;
        }
    };
    const emitEventsUntil = (startTime) => {
        while (nextEvent < events.length) {
            const event = events[nextEvent];
            if (event === undefined || event.time > (startTime ?? Number.POSITIVE_INFINITY))
                break;
            rows.push(eventRow(event, t));
            nextEvent += 1;
        }
    };
    for (const step of shown) {
        emitCompactionsUntil(step.startTime);
        emitEventsUntil(step.startTime);
        const cells = metricsCells(step, t);
        const gap = gaps.get(step.step);
        const visibleGap = gap !== undefined && gap >= STEP_GAP_MIN_MS ? gap : undefined;
        const expanded = open[step.step] === true;
        const hasAnswer = step.answerBody !== null;
        const hasDetail = step.calls.length > 0 || hasAnswer;
        const rowClass = [];
        if (hasDetail)
            rowClass.push(css.stepRowClickable);
        if (step.toolErrors > 0)
            rowClass.push(css.stepRowError);
        rows.push(element("tr", { key: `step:${turn.turn}:${step.step}`, className: cx(...rowClass), onClick: hasDetail ? () => { onToggleDetail(step.step); } : undefined, title: hasDetail ? t('detail.title') : undefined },
            element("td", { className: css.stepCell },
                hasDetail
                    ? (element("button", { type: "button", className: css.rowToggle, "aria-expanded": expanded, "aria-label": t('step.toggle.aria', { step: step.step }), title: t('detail.title'), onClick: (event) => {
                            event.stopPropagation();
                            onToggleDetail(step.step);
                        } }, t('step.label', { step: step.step })))
                    : t('step.label', { step: step.step }),
                scopeMarkers(step, t),
                isNumber(step.startTime)
                    ? null
                    : (element("span", { className: css.partialHint, title: t('step.partial.title') }, ` · ${t('step.partial')}`)),
                hasDetail ? (element("span", { className: css.detailHint }, ` · ${expanded ? t('detail.hide') : t('detail.show')}`)) : null),
            element("td", { className: css.promptCell, title: isNumber(step.startTime)
                    ? [
                        t('step.started.title', { time: formatDateTimeMs(step.startTime) }),
                        ...visibleGap === undefined ? [] : [t('bar.gap', { value: formatMs(visibleGap) })],
                    ].join('\n')
                    : undefined },
                element("span", { className: css.stepWhen }, isNumber(step.startTime)
                    ? (element(Fragment, null,
                        element("span", { className: css.stepClock }, formatStepClock(step.startTime)),
                        visibleGap === undefined
                            ? null
                            : (element("span", { className: css.stepGap }, t('bar.gap', { value: formatMs(visibleGap) })))))
                    : null)),
            stepDidCell(step, t),
            element(ContextCell, { value: step.context, className: css.stepMetric, delta: deltas === null ? null : deltas.get(step.step) ?? null }),
            element(MetricCells, { cells: cells, className: css.stepMetric }),
            element(TimeCell, { value: step, scale: stepScale, gap: gaps.get(step.step), className: css.stepMetric, trackClass: css.barStep, now: now, t: t })));
        if (expanded)
            rows.push(stepDetailRow(step, t, state, onControl));
    }
    emitCompactionsUntil(null);
    emitEventsUntil(null);
    return rows;
}
function turnRows(options) {
    const { turn, t, loadImage, now, open, state, turnScale, contextMode, showEvents, showContextDelta, contextDelta, onToggle, onToggleDetail, onControl, } = options;
    const cells = metricsCells(turn, t);
    const rows = [
        element("tr", { key: `turn:${turn.turn}`, "data-turn": turn.turn, className: css.turnRow, onClick: onToggle, title: t('turn.toggle.title') },
            element("td", { className: css.turnCell },
                element("button", { type: "button", className: css.rowToggle, "aria-expanded": open, "aria-label": t('turn.toggle.aria', { turn: turn.turn }), title: t('turn.toggle.title'), onClick: (event) => {
                        event.stopPropagation();
                        onToggle();
                    } }, t('turn.label', { turn: turn.turn })),
                isNumber(turn.startTime) ? (element("span", { className: css.turnClock, title: t('turn.started', { time: formatDateTime(turn.startTime) }) }, ` · ${formatDateTimeShort(turn.startTime)}`)) : null,
                scopeMarkers(turn, t)),
            element(PromptCell, { turn: turn, t: t, className: css.promptCellTurn, loadImage: loadImage }),
            turnDidCell(turn, t),
            element(ContextCell, { value: turnContext(turn, contextMode), className: css.turnMetric, delta: contextDelta }),
            element(MetricCells, { cells: cells, className: css.turnMetric }),
            element(TimeCell, { value: turn, scale: turnScale, gap: undefined, className: css.turnMetric, trackClass: css.barTurn, now: now, t: t })),
    ];
    if (!open)
        return rows;
    const controls = moreRows(turn, t, state, onControl);
    if (controls !== null)
        rows.push(controls);
    rows.push(...stepRows({ turn, t, now, state, showEvents, showContextDelta, onToggleDetail, onControl }));
    return rows;
}
function TableButton({ caption, enabled, onClick }) {
    return (element("button", { type: "button", className: enabled ? css.button : css.buttonOff, disabled: !enabled, onClick: enabled ? onClick : undefined }, caption));
}
export { COLUMNS, defaultTurnOpen, EMPTY_STEP_VIEW, stepRows, moreRows, TotalsRow, TableButton, ContextCell, MetricCells, metricsCells, TimeCell, scopeMarkers, turnDidCell, totalSpan, isTimeRunning, LOAD_OLDER_THRESHOLD, turnRows, createViewState };
