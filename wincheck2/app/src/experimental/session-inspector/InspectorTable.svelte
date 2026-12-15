<script>
// Port of InspectorTable (views/InspectorTable.tsx): virtualized raw-data table shared by the Session log and Chat
// structure presentations. useVirtualizer → createVirtualizer over @tanstack/virtual-core (virtualizer.svelte.js);
// refs stay plain variables; React layout effects → $effect in the original declaration order; modeSelector is a
// snippet. `committed` is reactive so the anchored offset is dropped once its layout is committed.
import { untrack } from 'svelte';
import { defaultRangeExtractor } from '@tanstack/virtual-core';
import { nativeControlProps } from '../../primitives/control-dom.js';
import { InspectorTableHierarchy, inspectorRowCollapsed } from '../../ported/packages/experimental/session-inspector/src/client/views/table-model.ts';
import { inspectorJson } from '../../ported/packages/experimental/session-inspector/src/client/views/raw-json.ts';
import { InspectorTableLayout, INSPECTOR_ROW_HEIGHT } from '../../ported/packages/experimental/session-inspector/src/client/views/table-layout.ts';
import { InspectorTypeFilter } from '../../ported/packages/experimental/session-inspector/src/client/views/type-filter.ts';
import css from '../../ported/packages/experimental/session-inspector/src/client/views/inspector.module.css';
import DataRow from './DataRow.svelte';
import InspectorDetails from './InspectorDetails.svelte';
import InspectorJsonTree from './InspectorJsonTree.svelte';
import InspectorObjectTree from './InspectorObjectTree.svelte';
import TypeFilter from './TypeFilter.svelte';
import { createVirtualizer } from './virtualizer.svelte.js';

let { title, flash, reducedMotion, showTime, modeSelector, objects, navigation, pickedRow, notice,
  useRows, useRecord, useSession, loadOlder, typeOf, t, Portal } = $props();

const allRows = $derived(useRows(value => value));
const hasMore = $derived(useSession(value => value.hasMore));
const loading = $derived(useSession(value => value.loadingOlder));
const openError = $derived(useSession(value => value.openError));
let failure = $state(null);
let selected = $state(null);
const record = $derived(useRecord(selected ?? ''));
const rowLabel = $derived(`${record?.type ?? ''} · ${record?.identity ?? selected}`);
let objectHistory = $state.raw(null);
const objectTarget = $derived(objectHistory?.references.at(-1));
let reveal = $state.raw(null);
let appliedReveal = null;
let appliedPick = undefined;
let disclosures = $state.raw(new Map());
let typeQuery = $state('');
const typeFilter = $derived(new InspectorTypeFilter(typeQuery));
const filtered = $derived(typeFilter.apply(allRows, typeOf));
const suggestTypes = $derived.by(() => {
  const rows = allRows, type = typeOf;
  return query => new InspectorTypeFilter(query).suggest(rows, type);
});
let scroller = $state();
let followMode = 'tail';
let viewport = { offset: 0, height: 600 };
let disclosureAnchor = undefined;
let spacingGeneration = $state(0);

function toggle(row, element) {
  const host = scroller;
  followMode = 'manual';
  disclosureAnchor = { key: row.key,
    top: element.getBoundingClientRect().top - host.getBoundingClientRect().top - host.clientTop };
  viewport = { offset: host.scrollTop, height: host.clientHeight };
  const previous = disclosures;
  const next = new Map(previous);
  next.set(row.key, { state: row.disclosure, collapsed: !inspectorRowCollapsed(row, previous) });
  disclosures = next;
}
function locateChat(target) { navigation?.reveal(target ?? {}); }
function select(key) {
  selected = key;
  objectHistory = null;
  const target = navigation?.target(key);
  locateChat(target);
}
function revealRow(key) {
  const clearFilter = typeFilter.active && !filtered.rows.some(row => row.key === key);
  const source = clearFilter ? allRows : filtered.rows;
  if (clearFilter) typeQuery = '';
  followMode = 'scroll';
  selected = key;
  const next = new Map(disclosures);
  const byKey = new Map(source.map(row => [row.key, row]));
  let parent = byKey.get(key)?.parent;
  while (parent !== undefined) {
    const row = byKey.get(parent);
    if (row === undefined) break;
    next.set(parent, { state: row.disclosure, collapsed: false });
    parent = row.parent;
  }
  disclosures = next;
  reveal = { key, pulse: (reveal?.pulse ?? 0) + 1 };
}
function navigate(reference) {
  const previous = objectHistory;
  objectHistory = {
    rootKey: previous?.rootKey ?? selected,
    rootLabel: previous?.rootLabel ?? rowLabel,
    references: [...(previous?.references ?? []), reference],
  };
  locateChat(reference.target);
  if (reference.rowKey !== undefined) revealRow(reference.rowKey);
}
function backToObject(index) {
  const history = objectHistory;
  const reference = history.references[index - 1];
  const key = index === 0 ? history.rootKey : reference?.rowKey;
  const target = index === 0 ? navigation?.target(history.rootKey) : reference?.target;
  objectHistory = index === 0 ? null : { ...history, references: history.references.slice(0, index) };
  if (key !== undefined) revealRow(key);
  locateChat(target);
}
$effect(() => {
  const picked = pickedRow, rows = allRows;
  if (picked === undefined || appliedPick === picked || !rows.some(row => row.key === picked.key)) return;
  appliedPick = picked;
  untrack(() => {
    objectHistory = null;
    revealRow(picked.key);
  });
});
const hierarchy = $derived(new InspectorTableHierarchy(filtered.rows, disclosures));
const rows = $derived(hierarchy.rows);
let committed = $state.raw(undefined);
const layout = $derived.by(() => {
  const current = hierarchy, choices = disclosures, generation = spacingGeneration;
  return untrack(() => new InspectorTableLayout(current,
    committed?.disclosures === choices && committed.spacingGeneration === generation ? committed.layout : undefined,
    viewport, disclosureAnchor));
});
const anchoredOffset = $derived(committed?.layout !== layout ? layout.scrollOffset : undefined);
let seen = new Map();
let initialized = false;
const arrivals = $derived.by(() => {
  const now = performance.now();
  const next = new Map(allRows.map(row => [row.key, seen.get(row.key) ?? (initialized ? now : -Infinity)]));
  if (allRows.length > 0) initialized = true;
  seen = next;
  return next;
});
let instance;
const virtual = createVirtualizer(() => {
  const current = layout, offset = anchoredOffset;
  return {
    count: current.items.length, getScrollElement: () => scroller ?? null,
    estimateSize: index => current.items[index].size, getItemKey: index => current.items[index].key, overscan: 12,
    initialRect: { width: 0, height: 600 },
    anchorTo: current.scrollOffset !== undefined || followMode === 'manual' ? 'start' : 'end', scrollEndThreshold: 40,
    paddingStart: INSPECTOR_ROW_HEIGHT, scrollPaddingStart: INSPECTOR_ROW_HEIGHT,
    rangeExtractor: (range) => {
      const top = offset ?? instance.scrollOffset;
      // Render the anchored viewport before the layout effect moves the scrollport.
      const visible = offset === undefined ? range : { ...range,
        startIndex: Math.max(0, Math.floor(top / INSPECTOR_ROW_HEIGHT) - 1),
        endIndex: Math.min(range.count - 1, Math.ceil((top + viewport.height) / INSPECTOR_ROW_HEIGHT) - 1),
      };
      return [...new Set([...current.stickyIndexesAtOffset(top), ...defaultRangeExtractor(visible)])]
        .sort((left, right) => left - right);
    },
    paddingEnd: current.bottomPadding,
  };
}, (v) => {
  const viewportHeight = v.scrollRect?.height;
  const items = v.getVirtualItems();
  return { viewportHeight, items, scrollOffset: v.scrollOffset, totalSize: v.getTotalSize() };
});
instance = virtual.instance;
const viewportHeight = $derived(virtual.current.viewportHeight);
function applyTypeFilter(query) {
  followMode = 'scroll';
  typeQuery = new InspectorTypeFilter(query).query;
  disclosures = new Map();
  spacingGeneration += 1;
  selected = null; objectHistory = null; reveal = null;
  instance.scrollToOffset(0);
}
$effect(() => {
  const current = layout, choices = disclosures, generation = spacingGeneration, height = viewportHeight, offset = anchoredOffset;
  untrack(() => {
    if (offset !== undefined) instance.scrollToOffset(offset);
    else if (followMode === 'tail' && current.bottomPadding === 0) instance.scrollToEnd();
    viewport = { offset: scroller.scrollTop, height: height ?? 600 };
    disclosureAnchor = undefined;
    committed = { layout: current, disclosures: choices, spacingGeneration: generation };
  });
});
$effect(() => {
  const current = layout, target = reveal;
  if (target === null || appliedReveal === target) return;
  const index = current.items.findIndex(item => item.key === target.key);
  if (index === -1) return;
  untrack(() => instance.scrollToIndex(index, { align: 'center' }));
  appliedReveal = target;
});
const items = $derived(virtual.current.items);
const sticky = $derived(new Map(layout.stickyIndexesAtOffset(anchoredOffset ?? virtual.current.scrollOffset)
  .map((index, level) => [index, level])));
const bottom = $derived.by(() => {
  const lastItem = items.at(-1);
  return lastItem === undefined ? 0 : Math.max(0, virtual.current.totalSize - lastItem.end);
});
const detail = $derived(inspectorJson(objects === undefined ? record?.value : undefined));
const detailValue = $derived(objectTarget === undefined ? record?.value : objectTarget.read());
const breadcrumbs = $derived([objectHistory?.rootLabel ?? rowLabel,
  ...(objectHistory?.references.map(reference => `${t(`object.${reference.kind}`)} · ${reference.identity}`) ?? [])]);
const columns = $derived(showTime ? 5 : 4);
const spacer = height => nativeControlProps({ style: { height, padding: 0 } }).style;
function onscroll({ currentTarget }) {
  viewport.offset = currentTarget.scrollTop;
  if (followMode !== 'manual') {
    followMode = currentTarget.scrollHeight - currentTarget.clientHeight - currentTarget.scrollTop <= 40 ? 'tail' : 'scroll';
  }
}
const detailsChildren = $derived(objects === undefined && (record === undefined || detail.failed) ? undefined : detailsBody);
</script>
{#snippet detailsBody()}{#if objects === undefined}{#key selected}<InspectorJsonTree text={detail.text} {t} />{/key}{:else}<nav class={css.objectBreadcrumbs} aria-label={t('object.navigation')}><ol>{#each breadcrumbs as label, index (index)}<li>{#if index > 0}<span aria-hidden="true">›</span>{/if}<button type="button" title={label} disabled={index === breadcrumbs.length - 1}
          aria-current={index === breadcrumbs.length - 1 ? 'page' : undefined}
          onclick={() => { backToObject(index); }}>{label}</button></li>{/each}</ol></nav>{#key objectTarget?.id ?? selected}<InspectorObjectTree value={detailValue} {objects} {navigate} {t} />{/key}{/if}{/snippet}
<section class={css.root} aria-label={title}><div class={css.toolbar}><span>{#if modeSelector !== undefined}{@render modeSelector()}{:else}{title}{/if} · {typeFilter.active ? `${filtered.matches.size} / ${allRows.length}` : allRows.length}</span>{#if hasMore}<button type="button" disabled={loading} onclick={() => {
        followMode = 'scroll';
        failure = null;
        void loadOlder().catch((error) => { failure = String(error); });
      }}>{loading ? t('table.loading') : t('table.older')}</button>{/if}<button type="button" onclick={() => { followMode = 'tail'; spacingGeneration += 1; }}>{t('table.latest')}</button></div>{#if notice !== undefined}<div class={css.pickNotice} role="status">{notice}</div>{/if}{#if failure !== null || openError !== null}<p role="alert">{failure ?? openError?.message}</p>{/if}<div bind:this={scroller} class={css.scroller} {onscroll}><table class={css.table} aria-label={title} aria-rowcount={rows.length + 1}><thead><tr><th class={css.idColumn}>{t('table.id')}</th><th class={css.typeColumn}><span class={css.typeHeader}>{t('table.type')}<TypeFilter value={typeQuery} suggest={suggestTypes} apply={applyTypeFilter} {t} {Portal} /></span></th><th class={css.locationColumn}>{t('table.location')}</th>{#if showTime}<th class={css.timeColumn}>{t('table.time')}</th>{/if}<th>{t('table.data')}</th></tr></thead><tbody>{#each items as item, position (item.key)}{@const gap = item.start - (items[position - 1]?.end ?? INSPECTOR_ROW_HEIGHT)}{@const entry = layout.items[item.index]}{@const arrival = arrivals.get(entry.row.key)}{#if gap > 0}<tr aria-hidden="true"><td colspan={columns} style={spacer(gap)}></td></tr>{/if}<DataRow row={entry.row} selected={entry.row.key === selected}
            context={typeFilter.active && !filtered.matches.has(entry.row.key)}
            branch={hierarchy.isBranch(entry.row.key)} collapsed={inspectorRowCollapsed(entry.row, disclosures)}
            stickyLevel={sticky.get(item.index)}
            pulse={reveal?.key === entry.row.key ? reveal.pulse : 0}
            added={performance.now() - arrival < 700}
            {useRecord} {select} {toggle} {flash} {reducedMotion} {showTime} {t} />{/each}{#if bottom > 0}<tr aria-hidden="true" data-inspector-fold-space={layout.bottomPadding > 0 ? '' : undefined}><td colspan={columns} style={spacer(bottom)}></td></tr>{/if}</tbody></table>{#if rows.length === 0}<p class={css.empty}>{t('table.empty')}</p>{/if}</div>{#if selected !== null}<InspectorDetails failed={detail.failed}
    text={record === undefined ? t('table.removed') : detail.failed ? `${t('table.rawError')}\n${detail.text}` : detail.text}
    close={() => { selected = null; objectHistory = null; }} {t} children={detailsChildren} />{/if}</section>
