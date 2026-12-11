<script>
  import {onMount, untrack} from 'svelte';
  import {Virtualizer, elementScroll, observeElementRect, observeElementOffset} from '@tanstack/virtual-core';
  import {groupTrajectoryVirtualRows, trajectoryVirtualRecordKey} from '../client-modules/packages/client/ui-trajectory/src/client/trajectory-virtual-rows.js';
  import {trajectoryRecordId} from '../client-modules/packages/client/ui-trajectory/src/client/trajectory-record.js';
  import {BOTTOM_FOLLOW_THRESHOLD_PX, OLDER_LOAD_THRESHOLD_PX, HISTORY_LOAD_ROW_HEIGHT_PX,
    VIRTUALIZATION_THRESHOLD, VIRTUAL_OVERSCAN_ROWS, VIRTUAL_INITIAL_VIEWPORT_HEIGHT_PX, stableStructure} from './trajectory-viewport.js';

  let {records, t, row, hasMore = false, loadOlder, historyStartSeq = 0, initialLoading = false,
    olderLoading = false, focused = null, scrollRequest, onScrollApplied, onLoadError} = $props();
  let pane = $state();
  let ready = $state(false);
  let loading = $state(false);
  let mounted = false;
  let measurementCleanupQueued = false;
  let follow = false;
  let anchor;
  let lastScroll;
  const shape = stableStructure();
  const rows = $derived(groupTrajectoryVirtualRows(records));
  const structure = $derived(shape(rows));
  const enabled = $derived(hasMore || records.length > VIRTUALIZATION_THRESHOLD);
  const margin = $derived(hasMore ? HISTORY_LOAD_ROW_HEIGHT_PX : 0);
  const busy = $derived(loading || olderLoading);
  const recordIndexes = $derived.by(() => {
    const indexes = new Map();
    for (const [i, group] of rows.entries()) {
      for (const {record, logicalIndex} of group.entries) {
        if (!record.collapsedSummaryKind)
          indexes.set(trajectoryRecordId(record.cell), {i, logicalIndex});
      }
    }
    return indexes;
  });

  function options(items, active, scrollMargin) {
    return {
      enabled:active, count:active ? items.length : 0, getScrollElement:() => pane ?? null,
      estimateSize:i => items[i]?.height ?? 30, getItemKey:i => items[i]?.key ?? i,
      initialRect:{width:0, height:VIRTUAL_INITIAL_VIEWPORT_HEIGHT_PX},
      anchorTo:'end', overscan:VIRTUAL_OVERSCAN_ROWS, scrollMargin,
      scrollEndThreshold:BOTTOM_FOLLOW_THRESHOLD_PX, followOnAppend:'auto',
      observeElementRect:(instance, emit) => observeElementRect(instance, rect => {
        // A retained tab can be mounted before its pane has layout.
        if (rect.height > 0) emit(rect);
      }),
      observeElementOffset, scrollToFn:elementScroll,
      // The Svelte row snippet can also contain a heading. Keep the pinned
      // estimate offscreen and use the real height once the item is on screen.
      measureElement(node, entry, instance) {
        const size = entry?.borderBoxSize?.[0]?.blockSize ?? node.offsetHeight;
        const index = instance.indexFromElement(node);
        return size > 0 ? Math.round(size) : instance.itemSizeCache.get(instance.options.getItemKey(index)) ?? instance.options.estimateSize(index);
      },
      onChange:instance => { windowRows = windowFor(instance); },
    };
  }

  function windowFor(instance) {
    const items = instance.getVirtualItems();
    const scrollMargin = instance.options.scrollMargin;
    return {
      start:items[0]?.index ?? 0, end:items.length ? items.at(-1).index + 1 : 0,
      top:Math.max(0, (items[0]?.start ?? 0) - scrollMargin),
      bottom:items.length ? Math.max(0, instance.getTotalSize() + scrollMargin - items.at(-1).end) : 0,
    };
  }

  const virtualizer = untrack(() => new Virtualizer(options(structure, enabled, margin)));
  let windowRows = $state.raw(untrack(() => windowFor(virtualizer)));
  const from = $derived(enabled ? windowRows.start : 0);
  const rendered = $derived(enabled ? rows.slice(from, windowRows.end) : rows);

  onMount(() => {
    mounted = true;
    const dispose = virtualizer._didMount();
    return () => {
      mounted = false;
      anchor = undefined;
      dispose();
    };
  });
  $effect.pre(() => {
    const next = options(structure, enabled, margin);
    untrack(() => {
      virtualizer.setOptions(next);
      windowRows = windowFor(virtualizer);
    });
  });
  $effect(() => {
    const element = pane, active = enabled, first = historyStartSeq, waiting = initialLoading;
    structure;
    margin;
    if (!element) return;
    untrack(() => {
      virtualizer._willUpdate();
      if (anchor && anchor.seq !== first) {
        if (!active) element.scrollTop = anchor.top + element.scrollHeight - anchor.height;
        anchor = undefined;
        follow = false;
      } else if (!ready && !waiting) {
        follow = true;
        if (active) virtualizer.scrollToEnd({behavior:'auto'});
        else element.scrollTop = element.scrollHeight;
        ready = true;
      } else if (ready && follow && !active) {
        element.scrollTop = element.scrollHeight;
      }
    });
  });

  // Refresh observation on index changes (including prepends) and release
  // detached group elements when Svelte removes a virtual window.
  function measure(node, index) {
    function observe(i) {
      if (i === undefined) return;
      node.dataset.index = String(i);
      virtualizer.measureElement(node);
    }
    observe(index);
    return {update:observe, destroy() {
      if (measurementCleanupQueued) return;
      measurementCleanupQueued = true;
      queueMicrotask(() => {
        measurementCleanupQueued = false;
        if (mounted) virtualizer.measureElement(null);
      });
    }};
  }

  async function requestOlder(requireTop) {
    if (!pane || !hasMore || !loadOlder || busy || (requireTop && pane.scrollTop > OLDER_LOAD_THRESHOLD_PX)) return;
    loading = true;
    const saved = {seq:historyStartSeq, top:pane.scrollTop, height:pane.scrollHeight};
    anchor = saved;
    try {
      const advanced = await loadOlder();
      if (!advanced && anchor === saved) anchor = undefined;
    } catch (error) {
      if (anchor === saved) anchor = undefined;
      if (mounted) {
        if (onLoadError) onLoadError(error);
        else console.error(error);
      }
    } finally {
      if (mounted) loading = false;
    }
  }
  function onscroll() {
    follow = pane.scrollHeight - pane.clientHeight - pane.scrollTop <= BOTTOM_FOLLOW_THRESHOLD_PX;
    void requestOlder(true);
  }
  function rowElement(position) {
    return pane.querySelector('[data-record-position="' + position + '"]');
  }
  function scrollTo(target, align) {
    follow = false;
    if (enabled) virtualizer.scrollToIndex(target.i, {align, behavior:'smooth'});
    else rowElement(target.logicalIndex)?.scrollIntoView?.({block:align, behavior:'smooth'});
  }
  $effect(() => {
    const request = scrollRequest;
    if (!ready || !request || request === lastScroll) return;
    const target = recordIndexes.get(request.id);
    if (!target) return;
    untrack(() => {
      lastScroll = request;
      scrollTo(target, 'center');
      onScrollApplied?.(request);
    });
  });
  $effect(() => {
    if (!ready || !pane || !focused?.size) return;
    const targets = [];
    for (const [i, group] of rows.entries()) {
      for (const {record, logicalIndex} of group.entries) {
        if (record.collapsedSummaryKind || record.cell.requestOnly || !focused.has(record.cell.index)) continue;
        targets.push({i, logicalIndex});
      }
    }
    if (!targets.length) return;
    const first = targets[0], last = targets.at(-1);
    const height = enabled
      ? rows.slice(first.i, last.i + 1).reduce((sum, item) => sum + item.height, 0)
      : (rowElement(last.logicalIndex)?.getBoundingClientRect().bottom ?? 0) -
        (rowElement(first.logicalIndex)?.getBoundingClientRect().top ?? 0);
    const tooTall = height > pane.clientHeight;
    scrollTo(tooTall ? first : targets[Math.floor((targets.length - 1) / 2)], tooTall ? 'start' : 'center');
  });
</script>

<div class="viewport" bind:this={pane} data-trajectory-scroll="" {onscroll}>
  {#if initialLoading || !ready}
    <div class="initial" role="status" aria-live="polite">{t('history.loadingTrajectory')}</div>
  {/if}
  <div role="table" aria-rowcount={records.length + Number(hasMore)} data-scroll-ready={ready || undefined}>
    {#if hasMore}
      <div role="row" aria-rowindex="1" class="history" data-history-load="" style:height={margin + 'px'}>
        <div role="cell">
          <button type="button" disabled={busy || !loadOlder} aria-label={t(busy ? 'history.loadingEarlierAria' : 'history.loadEarlier')}
            onclick={() => requestOlder(false)}>{t(busy ? 'history.loadingEarlier' : 'history.loadEarlier')}</button>
          <span class="sr-only" role="status" aria-live="polite">{busy ? t('history.loadingEarlier') : ''}</span>
        </div>
      </div>
    {/if}
    {#if enabled && windowRows.top > 0}
      <div aria-hidden="true" data-virtual-spacer="top" style:height={windowRows.top + 'px'}></div>
    {/if}
    {#each rendered as group, offset (structure[from + offset].key)}
      {@const index = from + offset}
      <div role="presentation" class="item" use:measure={enabled ? index : undefined}>
        {#each group.entries as {record, logicalIndex}, n (trajectoryVirtualRecordKey(record))}
          <div role="row" aria-rowindex={logicalIndex + 1 + Number(hasMore)}
            data-trajectory-row-key={trajectoryVirtualRecordKey(record)} data-record-position={logicalIndex}
            data-virtual-position={enabled ? logicalIndex : undefined}
            data-terminal-request-boundary={record.cell.requestOnly && n === group.entries.length - 1 || undefined}>
            <div role="cell">{@render row(record, logicalIndex, record.cell.requestOnly === true && n === group.entries.length - 1)}</div>
          </div>
        {/each}
      </div>
    {/each}
    {#if enabled && windowRows.bottom > 0}
      <div aria-hidden="true" data-virtual-spacer="bottom" style:height={windowRows.bottom + 'px'}></div>
    {/if}
  </div>
</div>

<style>
  .viewport { overflow-y:auto; overflow-x:hidden; overflow-anchor:none; position:relative; min-width:0; max-height:var(--trajectory-viewport-height,58dvh); }
  .item { display:flow-root; }
  .history { box-sizing:border-box; display:grid; align-items:center; }
  .history button { font:inherit; }
  .initial { position:sticky; z-index:1; top:0; height:0; }
  .sr-only { position:absolute; width:1px; height:1px; overflow:hidden; clip-path:inset(50%); }
</style>
