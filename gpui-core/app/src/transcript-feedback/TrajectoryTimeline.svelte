<script>
  import {onDestroy, untrack} from 'svelte';
  import {deriveTrajectoryTimeline} from '../client-modules/packages/client/ui-trajectory/src/client/timeline.js';
  import Tooltip from '../primitives/Tooltip.svelte';
  import {TIMELINE_TOOLTIP_DELAY_MS, timelineRecordDetail, timelineTooltipLabel, rangeFraction,
    timelineDomain, timelineGestures, reconcileRange, reconcileModel, revealSelection} from './trajectory-timeline-controls.js';

  let {turns, t, mode, range, hasEarlierRecords = false, onLoadEarlier, selectedIndex = null,
    searchMatchIndexes = null, onRangeChange, onRecordSelect, onRecordFocus, describe} = $props();
  const dragRef = {current:null}, panRef = {current:null};
  let root = $state(), track = $state();
  let viewport = $state.raw(null);
  let hover = $state.raw(null), draft = $state.raw(null);
  let panning = $state(false), animate = $state(false), loading = $state(false);
  let retired = false;
  onDestroy(() => { retired = true; });
  const model = $derived(deriveTrajectoryTimeline(turns, mode));
  const details = $derived(new Map(turns.flatMap(turn => turn.groups.flatMap(group =>
    group.cells.map(cell => [cell.index, timelineRecordDetail(cell)])))));
  const domain = $derived(timelineDomain(model, viewport, hasEarlierRecords));
  const activeRange = $derived(draft ?? range);
  const selection = $derived(activeRange && model
    ? rangeFraction(activeRange, domain.domainStart, domain.domainDuration, model.start, model.end) : null);
  const spans = $derived(model?.spans.filter(span => span.index === selectedIndex ||
    span.end >= domain.domainStart && span.start <= domain.domainStart + domain.domainDuration) ?? []);
  const boundaries = $derived(model?.turnBoundaries.filter(bound => bound.time > model.start &&
    bound.time >= domain.domainStart && bound.time <= domain.domainStart + domain.domainDuration) ?? []);

  function setViewport(next) {
    viewport = typeof next === 'function' ? untrack(() => next(viewport)) : next;
  }
  const setAnimateViewport = value => { animate = value; };
  const gestures = $derived(timelineGestures({
    model, mode, range, viewport, ...domain, dragRef, panRef, trackRef:{current:track},
    setHover:value => { hover = value; }, setDraft:value => { draft = value; },
    setPanning:value => { panning = value; }, setViewport, setAnimateViewport, onRangeChange, onRecordSelect, onRecordFocus,
  }));
  $effect(() => reconcileRange(model, range, onRangeChange));
  $effect(() => reconcileModel(model, setViewport, setAnimateViewport));
  $effect(() => revealSelection(model, selectedIndex, setViewport, setAnimateViewport));
  $effect(() => {
    const section = root;
    if (!section) return;
    const wheel = event => gestures.onWheel(event);
    section.addEventListener('wheel', wheel, {passive:false});
    return () => section.removeEventListener('wheel', wheel);
  });

  async function loadEarlier() {
    if (!onLoadEarlier || loading) return;
    loading = true;
    try { await onLoadEarlier(); }
    finally { if (!retired) loading = false; }
  }
</script>

{#snippet earlier()}
  <Tooltip label={t(loading ? 'history.loadingEarlier' : 'history.clickToLoadEarlier')} side="right" delayMs={TIMELINE_TOOLTIP_DELAY_MS}>
    {#snippet children(attach, events)}
      <button class="earlier" type="button" data-earlier-history="" data-loading={loading || undefined}
        aria-label={t(loading ? 'history.loadingEarlierAria' : 'history.loadEarlier')} aria-disabled={loading || !onLoadEarlier}
        use:attach onpointermove={event => event.stopPropagation()} {...events({
          onclick:loadEarlier,
          onpointerenter:event => { event.stopPropagation(); hover = null; },
          onpointerdown:event => event.stopPropagation(),
        })}>…</button>
    {/snippet}
  </Tooltip>
{/snippet}

<section bind:this={root} aria-label={t('timeline.aria')}>
  <div class="labels" aria-hidden="true">
    <span>{t('column.input')}</span><span>{t('column.model')}</span><span>{t('column.tools')}</span>
  </div>
  {#if !model}
    <div class="track empty">{t('timeline.noTimingData')}{#if hasEarlierRecords}{@render earlier()}{/if}</div>
  {:else}
    <!-- svelte-ignore a11y_no_noninteractive_element_interactions, a11y_no_noninteractive_tabindex (the timeline also accepts keyboard focus to clear a selection) -->
    <div class="track" bind:this={track} role="group" tabindex="0" aria-label={t('timeline.overviewAria')}
      data-panning={panning || undefined}
      onkeydown={gestures.onKeyDown} onpointerdown={gestures.onPointerDown} onpointermove={gestures.onPointerMove}
      onpointerup={gestures.onPointerEnd} onpointercancel={gestures.onPointerCancel}
      onpointerleave={() => { if (!dragRef.current && !panRef.current) hover = null; }}
      ondblclick={event => { event.preventDefault(); onRangeChange(null); }} oncontextmenu={event => event.preventDefault()}>
      {#if domain.showsEarlierBoundary}{@render earlier()}{/if}
      {#if hover && hover.recordIndex === null && !draft}
        <span class="line" data-timeline-hover-line="" style:left={hover.fraction * 100 + '%'} aria-hidden="true"></span>
      {/if}
      {#if selection}
        {#each ['fill', 'edges'] as layer (layer)}
          <div class="range" class:edges={layer === 'edges'} style:--trajectory-selection-left={selection.start * 100 + '%'}
            style:--trajectory-selection-width={(selection.end - selection.start) * 100 + '%'} data-dragging={draft ? 'true' : undefined}
            aria-hidden="true"></div>
        {/each}
      {/if}
      <div class="domain" data-timeline-domain="" data-animate-viewport={animate || undefined}
        style:--trajectory-domain-left={-(domain.domainStart - model.start) / domain.domainDuration * 100 + '%'}
        style:--trajectory-domain-width={domain.fullDuration / domain.domainDuration * 100 + '%'}>
        {#each boundaries as boundary (boundary.turn)}
          <span class="boundary" style:left={(boundary.time - model.start) / domain.fullDuration * 100 + '%'}
            title={t('turn.label', {turn:boundary.turn})}></span>
        {/each}
        {#each spans as span (span.index)}
          {@const detail = details.get(span.index)}
          {@const ttft = detail?.ttftMs}
          {@const decoding = detail?.decodingMs}
          {@const timing = ttft !== undefined && decoding !== undefined && ttft + decoding > 0 ? ttft / (ttft + decoding) : null}
          {@const width = (span.end - span.start) / domain.fullDuration * 100}
          <Tooltip label={() => timelineTooltipLabel(span.kind, detail, t)} side="bottom" delayMs={TIMELINE_TOOLTIP_DELAY_MS}>
            {#snippet children(attach, events)}
              <button type="button" class="span" data-timeline-span={span.kind} data-timeline-record-index={span.index}
                data-kind={span.kind} data-error={span.isError || undefined} data-assistant-timing={timing === null ? undefined : 'true'}
                data-selected={activeRange ? String(span.start <= activeRange.end && span.end >= activeRange.start) : undefined}
                data-search-match={searchMatchIndexes ? String(searchMatchIndexes.has(span.index)) : undefined}
                data-hovered={hover?.recordIndex === span.index || undefined} data-equal-duration={mode === 'time' || undefined}
                data-current={selectedIndex === span.index || undefined} aria-pressed={selectedIndex === span.index}
                aria-label={describe?.(span.index) || timelineTooltipLabel(span.kind, detail, t)}
                style:--trajectory-span-left={(span.start - model.start) / domain.fullDuration * 100 + '%'}
                style:--trajectory-span-width={width + '%'} style:--trajectory-span-gap={'min(' + width * .08 + '%, 1px)'}
                style:--trajectory-assistant-ttft={timing === null ? undefined : timing * 100 + '%'}
                style:top={span.lane * 1.1 + .24 + 'rem'}
                use:attach {...events({onclick:event => {
                  if (event.detail === 0) { onRangeChange(null); onRecordSelect?.(span.index); }
                }})}></button>
            {/snippet}
          </Tooltip>
        {/each}
      </div>
    </div>
  {/if}
</section>

<style>
  section { display:grid; grid-template-columns:max-content minmax(0,1fr); align-items:stretch; gap:.45rem; margin-block:.65rem; }
  .labels { display:grid; grid-template-rows:repeat(3,1.1rem); padding-block:.24rem; font-size:.8em; align-items:center; }
  .track { position:relative; height:3.8rem; overflow:hidden; user-select:none; touch-action:none; border-block:1px solid color-mix(in srgb,currentColor 20%,transparent); }
  .empty { display:grid; align-items:center; justify-content:center; }
  .track[data-panning='true'] { cursor:grabbing; }
  .domain { position:absolute; inset-block:0; left:var(--trajectory-domain-left); width:var(--trajectory-domain-width); }
  .earlier { position:absolute; z-index:4; inset-inline-start:0; bottom:0; font:inherit; cursor:pointer; }
  .line,.boundary,.range { position:absolute; inset-block:0; pointer-events:none; }
  .line,.boundary { border-inline-start:1px solid color-mix(in srgb,currentColor 38%,transparent); }
  .range { left:var(--trajectory-selection-left); width:var(--trajectory-selection-width); background:color-mix(in srgb,Highlight 20%,transparent); }
  .edges { z-index:2; background:transparent; border-inline:1px solid Highlight; }
  .span { position:absolute; height:.87rem; left:calc(var(--trajectory-span-left) + var(--trajectory-span-gap)); width:max(2px,calc(var(--trajectory-span-width) - 2 * var(--trajectory-span-gap))); border:0; border-radius:.16rem; padding:0; background:#526c83; cursor:pointer; }
  .span[data-kind="message"],.span[data-kind="compacted"] { background:#5365a2; }
  .span[data-assistant-timing] { background:linear-gradient(to right,#7484b1 var(--trajectory-assistant-ttft),#5365a2 var(--trajectory-assistant-ttft)); }
  .span[data-kind="tool"],.span[data-kind="subtool"] { background:#48786c; }
  .span[data-error] { background:#a84e52; }
  .span[data-search-match="false"],.span[data-selected="false"] { opacity:.3; }
  .span:focus-visible,.span[data-current],.span[data-hovered] { z-index:1; outline:2px solid Highlight; outline-offset:1px; }
  @media (prefers-reduced-motion:no-preference) { .domain[data-animate-viewport] { transition:left 180ms ease-out; } }
</style>
