<script module>
const hour = 3600000;
function scaleAt(zoom, scales) {
  const position = Math.max(0, Math.min(scales.length - 1, zoom));
  const lower = Math.floor(position);
  const start = scales[lower];
  const end = scales[Math.ceil(position)];
  return start * (end / start) ** (position - lower);
}
function zoomFor(pixels, scales) {
  const upper = scales.findIndex(value => value >= pixels);
  if (upper <= 0) return upper === 0 ? 0 : scales.length - 1;
  const low = scales[upper - 1];
  const high = scales[upper];
  return upper - 1 + Math.log(pixels / low) / Math.log(high / low);
}
</script>
<script>
// Port of Schedule (Schedule.tsx): all hierarchy levels share one reverse time ruler; focus changes width and scale,
// never report identity.
import { untrack } from 'svelte';
import Button from '../../primitives/Button.svelte';
import { HISTORY_MS, MINUTE_MS, minuteAt } from '../../ported/packages/experimental/timeline/src/policy.ts';
import { formatDuration, formatPeriod, reportPeriods, savedPeriod } from './periods.js';
import { TimeScale } from './TimeScale.js';
let { view, cadence, state: viewState, now, update, openReport, t, locale = 'en' } = $props();
let scroll = $state();
let horizontal = $state();
let fontMetric = $state();
let viewport = $state(420);
let fontSize = $state(13);
let frameInset = $state(null);
const clock = $derived(minuteAt(now));
// Newly saved reports may end after the last minute tick; show them without a faster clock.
const liveAnchor = $derived(view.reports.reduce((latest, report) => (report.end < clock + MINUTE_MS ? Math.max(latest, report.end) : latest), clock));
const anchor = $derived(viewState.anchor ?? liveAnchor);
const pastLiveWindow = $derived(anchor <= liveAnchor - HISTORY_MS);
const scales = $derived([2, 24, 120, 360, 1200, 3600, viewport * 60]);
const configured = $derived(reportPeriods(cadence));
const spans = $derived(Array.from(
  { length: view.reports.reduce((count, report) => Math.max(count, report.level + 1), configured.length) },
  (_, index) => {
    const saved = view.reports.findLast(report => report.level === index);
    return configured[index] ?? (saved && savedPeriod(saved)) ?? MINUTE_MS;
  },
));
const blocks = $derived([...view.reports].sort((a, b) => b.end - a.end));
const available = $derived(blocks.filter(report => report.end > anchor - HISTORY_MS && report.start < anchor));
const latest = $derived(blocks.find(report => report.end <= liveAnchor));
const lastReceived = $derived(view.reports.at(-1)?.id ?? null);
const newReports = $derived(viewState.historyReport !== undefined && viewState.historyReport !== lastReceived && lastReceived !== null);
const historyReport = $derived(viewState.anchor === null ? lastReceived : viewState.historyReport);
const firstLevel = $derived(Math.max(0, spans.findIndex((_, index) => available.some(report => report.level === index))));
const canCollapse = $derived(spans.length > 1);
const level = $derived(viewState.level === 'all' && canCollapse
  ? null
  : typeof viewState.level === 'number' && viewState.level >= 0 && viewState.level < spans.length ? viewState.level : firstLevel);
const windowFor = (index, target, at = anchor, near = at - viewState.scrollMs) => {
  const candidates = blocks.filter(report => report.level === index && report.end > at - HISTORY_MS && report.start < at);
  const distance = report => Math.max(report.start - near, near - report.end, 0);
  const nearest = target ?? candidates.reduce((best, report) => (best === undefined || distance(report) < distance(best) ? report : best), undefined);
  const position = candidates.findIndex(report => report === nearest);
  const first = Math.max(0, Math.min(position - 1, candidates.length - 3));
  const durations = candidates.slice(first, first + 3).map(report => report.end - report.start).sort((a, b) => a - b);
  const span = spans[index];
  const typical = Math.max(MINUTE_MS, target === undefined ? durations[Math.floor(durations.length / 2)] ?? span : target.end - target.start);
  const fitted = (viewport * hour) / (typical * 4);
  const readable = target === undefined || target.end - target.start >= MINUTE_MS ? 0 : (fontSize * 8 * hour) / Math.max(1, target.end - target.start);
  const density = Math.max(viewport / (HISTORY_MS / hour), Math.min(viewport * 60, Math.max(fitted, readable)));
  const next = new TimeScale(at, density);
  const offset = Math.max(0, Math.min(next.height - viewport, next.position(nearest?.end ?? at) - viewport * 0.08));
  return { zoom: zoomFor(density, scales), scrollMs: at - next.time(offset) };
};
const initial = $derived(viewState.zoom === null ? windowFor(level ?? firstLevel) : { zoom: viewState.zoom, scrollMs: viewState.scrollMs });
const zoom = $derived(initial.zoom);
const scrollMs = $derived(initial.scrollMs);
const pixelsPerHour = $derived(Math.max(scaleAt(zoom, scales), viewport / (HISTORY_MS / hour)));
const scale = $derived(new TimeScale(anchor, pixelsPerHour));
const height = $derived(Math.max(viewport, scale.height));
const followLatest = $derived(viewState.anchor === null && viewState.zoom !== null && viewState.scrollMs > 0);
const position = $derived(followLatest ? scale.position(available[0]?.end ?? anchor) - viewport * 0.08 : scale.position(anchor - scrollMs));
const offset = $derived(Math.max(0, Math.min(height - viewport, position)));
const columns = $derived(`52px ${spans.map((_, index) => `minmax(48px, ${index === level ? 12 : 1}fr)`).join(' ')}`);
const upper = $derived(scale.time(Math.max(0, offset - viewport)));
const lower = $derived(scale.time(offset + viewport * 2));
const reports = $derived(available.filter(report => report.level < spans.length && report.end >= lower && report.start <= upper));
const major = $derived(scale.ticks(Math.max(0, offset - viewport), viewport * 3, fontSize * 8));
const minor = $derived.by(() => {
  const majorTimes = new Set(major.map(Number));
  return scale.ticks(Math.max(0, offset - viewport), viewport * 3, fontSize * 3).filter(tick =>
    !majorTimes.has(Number(tick)) &&
    major.every(value => Math.abs(scale.position(Number(value)) - scale.position(Number(tick))) > fontSize * 1.6));
});
const time = (value, precise = false) => new Date(value).toLocaleString(locale, {
  month: 'short', day: 'numeric', hour: '2-digit', minute: '2-digit', ...(precise ? { second: '2-digit' } : {}),
});
const tickLabel = value => new Date(value).toLocaleString(locale, {
  ...(new Date(value).toDateString() !== new Date(anchor).toDateString() || (viewport / pixelsPerHour) * hour >= 86400000
    ? { month: 'short', day: 'numeric' } : {}),
  ...((viewport / pixelsPerHour) * hour >= 86400000 ? {} : { hour: '2-digit', minute: '2-digit' }),
});
$effect(() => {
  const element = scroll, metric = fontMetric;
  return untrack(() => {
    const measure = () => {
      if (element.clientHeight > 0) viewport = element.clientHeight;
      frameInset = element.offsetWidth - element.clientWidth;
      const size = metric.getBoundingClientRect().height;
      if (size > 0) fontSize = size;
    };
    measure();
    const observer = typeof ResizeObserver === 'undefined' ? undefined : new ResizeObserver(measure);
    observer?.observe(element);
    observer?.observe(metric);
    return () => observer?.disconnect();
  });
});
$effect(() => {
  const left = viewState.scrollLeft;
  void spans.length;
  if (horizontal !== undefined && frameInset !== null) horizontal.scrollLeft = left;
});
$effect(() => {
  const top = offset;
  if (scroll !== undefined && Math.abs(scroll.scrollTop - top) > 0.5) scroll.scrollTop = top;
});
// Fit once when reports arrive. Only user navigation freezes the live anchor.
$effect(() => {
  const fit = viewState.zoom === null && available.length > 0, next = { zoom, scrollMs };
  if (fit) untrack(() => update(next));
});
const zoomAt = (value, pointer, scrollTop) => {
  const nextZoom = Math.max(0, Math.min(scales.length - 1, value));
  const nextScale = Math.max(scaleAt(nextZoom, scales), viewport / (HISTORY_MS / hour));
  const atPointer = scale.time(scrollTop + pointer);
  const next = new TimeScale(anchor, nextScale);
  const nextOffset = Math.max(0, Math.min(Math.max(0, next.height - viewport), next.position(atPointer) - pointer));
  const pinned = viewState.anchor !== null || nextOffset > 0;
  update({ zoom: nextZoom, anchor: pinned ? anchor : null, historyReport: pinned ? historyReport : undefined, scrollMs: anchor - next.time(nextOffset) });
};
const focus = (index, target) => {
  const nextAnchor = target === undefined && !pastLiveWindow ? liveAnchor : anchor;
  const fitted = windowFor(index, target, nextAnchor, scale.time(offset + viewport * 0.35));
  const pinned = viewState.anchor !== null || fitted.scrollMs > 0;
  // Apply the ruler and cards together; only the column widths animate.
  update({ level: index, ...fitted, anchor: pinned ? nextAnchor : null, historyReport: pinned ? historyReport : undefined });
};
// Own only modifier gestures. Ordinary wheel events retain native scrolling.
$effect(() => {
  const element = scroll;
  void zoom; void viewport;
  const wheel = (event) => {
    if ((!event.ctrlKey && !event.metaKey) || event.deltaY === 0) return;
    event.preventDefault();
    const delta = event.deltaY * (event.deltaMode === 1 ? 16 : event.deltaMode === 2 ? viewport : 1);
    zoomAt(zoom - Math.max(-240, Math.min(240, delta)) / 300, Math.max(0, Math.min(viewport, event.clientY - element.getBoundingClientRect().top)), element.scrollTop);
  };
  element.addEventListener('wheel', wheel, { passive: false });
  return () => { element.removeEventListener('wheel', wheel); };
});
const card = (report) => {
  const { start, end } = report;
  const [excerpt] = report.summary.progress;
  const top = scale.position(Math.min(anchor, end));
  const size = Math.max(1, Math.min(height, scale.position(start)) - top);
  const contentTop = Math.max(0, offset - top);
  const visibleSize = Math.max(0, Math.min(top + size, offset + viewport) - Math.max(top, offset));
  // Budget whole text lines and pin long-card labels to the visible viewport.
  const timeHeight = fontSize * 0.8 * 1.4;
  const lines = Math.floor((visibleSize - 14 - timeHeight - 4) / (fontSize * 1.5));
  const density = lines > 0 ? 'full' : visibleSize >= fontSize * 1.5 + 4 ? 'compact' : 'bar';
  const needsFocus = report.level !== level ||
    (density === 'bar' && zoom < zoomFor((fontSize * 8 * hour) / Math.max(1, end - start), scales) - 0.001);
  return { start, end, excerpt, top, size, contentTop, visibleSize, lines, density, needsFocus };
};
</script>
{#snippet ticks(values, kind)}{#each values as tick (`${kind}-${Number(tick)}`)}<div class={`timeline-tick timeline-tick-${kind}`} data-tick={Number(tick)} style:top={`${scale.position(Number(tick))}px`}><time>{tickLabel(Number(tick))}</time></div>{/each}{/snippet}
<section class="timeline-schedule" aria-label={t('reports')}><p class="timeline-muted timeline-scroll-hint">{t('scrollHint')}</p><div class="timeline-viewport"><span bind:this={fontMetric} class="timeline-font-metric" aria-hidden="true"></span><div bind:this={horizontal} class="timeline-table-scroll" onscroll={(event) => { const scrollLeft = event.currentTarget.scrollLeft; if (scrollLeft !== viewState.scrollLeft) update({ scrollLeft }); }}><div style:min-width={`${52 + spans.length * 48 + (frameInset ?? 0)}px`}><div class="timeline-column-headers" style:grid-template-columns={columns} role="group" aria-label={t('hierarchy')}><span class="timeline-ruler-heading">{t('time')}</span>{#each spans as span, index (index)}<!-- svelte-ignore a11y_role_supports_aria_props_implicit --><button data-level={index} data-history={String(index >= configured.length)} aria-description={index >= configured.length ? t('savedPeriod') : undefined} aria-pressed={String(level === index)} aria-label={`${formatPeriod(span)} ${t('column')}`} title={canCollapse && level === index ? t('equalColumns') : undefined} onclick={() => { if (canCollapse && level === index) update({ level: 'all' }); else focus(index); }}><span class="timeline-level-dot" aria-hidden="true"></span><strong>{formatPeriod(span)}</strong></button>{/each}</div><!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_static_element_interactions --><div bind:this={scroll} class="timeline-scroll" aria-label={t('history')} tabindex={0} onkeydown={(event) => {
  if (event.key === '+' || event.key === '=' || event.key === '-') {
    event.preventDefault();
    zoomAt(zoom + (event.key === '-' ? -1 : 1), viewport / 2, event.currentTarget.scrollTop);
  }
}} onscroll={(event) => {
  if (Math.abs(event.currentTarget.scrollTop - offset) < 1) return;
  const nextMs = anchor - scale.time(event.currentTarget.scrollTop);
  const pinned = nextMs > 0 || pastLiveWindow;
  update({ zoom, scrollMs: nextMs, anchor: pinned ? anchor : null, historyReport: pinned ? historyReport : undefined });
}}><div class="timeline-canvas" style:height={`${height}px`}><div class="timeline-now">{`${viewState.anchor === null ? t('now') : t('history')} · ${time(anchor)}`}</div>{@render ticks(minor, 'minor')}{@render ticks(major, 'major')}<div class="timeline-columns" style:grid-template-columns={columns}><span></span>{#each spans as _, index (index)}<div class="timeline-column" data-level={index} data-focused={String(level === index)}>{#each reports.filter(report => report.level === index) as report (report.id)}{@const c = card(report)}<button class="timeline-block" data-report-id={report.id} data-report-start={c.start} data-source={report.source} data-level={report.level} data-density={c.density} data-needs-focus={c.needsFocus ? 'true' : undefined} aria-label={`${t(c.needsFocus ? 'showReport' : 'openReport')}: ${time(c.start, c.end - c.start < MINUTE_MS)} – ${time(c.end, c.end - c.start < MINUTE_MS)}: ${c.excerpt}`} style:top={`${c.top}px`} style:height={`${c.size}px`} onclick={() => { if (c.needsFocus) focus(report.level, report); else openReport(report.id); }}><span class="timeline-block-content" style:top={`${c.contentTop}px`} style:height={c.density === 'bar' ? `${Math.max(1, c.visibleSize)}px` : undefined}><span class="timeline-block-open" aria-hidden="true">{`${t(c.needsFocus ? 'showShort' : 'openShort')} ↗`}</span><span class="timeline-block-mark" aria-hidden="true">⋯</span>{#if c.density === 'full'}<span class="timeline-block-time">{`${new Date(c.end).toLocaleTimeString(locale, { hour: '2-digit', minute: '2-digit' })} · ${c.end - c.start < 1000 ? t('underSecond') : formatDuration(c.end - c.start)}`}</span>{/if}{#if c.density !== 'bar'}<span class="timeline-block-copy" style:-webkit-line-clamp={Math.max(1, c.lines)}>{c.excerpt}</span>{/if}</span></button>{/each}</div>{/each}</div></div></div></div></div>{#if !(viewState.anchor === null && offset <= 0)}<Button className="timeline-return-now" onClick={() => {
  scroll?.focus({ preventScroll: true });
  update({ anchor: null, historyReport: undefined, scrollMs: 0, zoom });
}}><span aria-hidden="true">↑</span>{t(newReports ? 'returnNowNewReports' : 'returnNow')}</Button>{/if}</div>{#if available.length === 0}<div class="timeline-empty"><p class="timeline-muted" role="status">{t('emptyReports')}</p>{#if latest !== undefined}<Button onClick={() => {
  update({ level: latest.level, anchor: Math.max(latest.end, latest.start + 1), historyReport, scrollMs: 0, zoom: null });
  scroll?.focus({ preventScroll: true });
}}>{t('jumpToLastReport')}</Button>{/if}</div>{/if}</section>
