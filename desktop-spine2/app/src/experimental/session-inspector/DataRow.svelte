<script>
// Port of DataRow (views/InspectorTable.tsx): one virtual Inspector row; flashes on record updates (when the view
// flashes), arrival and navigation pulses unless reduced motion is requested.
import Tooltip from '../../primitives/Tooltip.svelte';
import { nativeControlProps } from '../../primitives/control-dom.js';
import { inspectorPreview } from '../../ported/packages/experimental/session-inspector/src/client/views/format.ts';
import { INSPECTOR_ROW_HEIGHT } from '../../ported/packages/experimental/session-inspector/src/client/views/table-layout.ts';
import css from '../../ported/packages/experimental/session-inspector/src/client/views/inspector.module.css';
let { row, selected, branch, collapsed, added, stickyLevel, pulse, context, select, toggle, useRecord, flash, reducedMotion,
  showTime, t } = $props();
const record = $derived(useRecord(row.key));
let element = $state();
// svelte-ignore state_referenced_locally
let previous = record;
let previousPulse = 0;
$effect(() => {
  const current = record, isAdded = added, flashes = flash, reduced = reducedMotion, currentPulse = pulse;
  const changed = previous !== current;
  previous = current;
  const navigated = currentPulse > 0 && previousPulse !== currentPulse;
  previousPulse = currentPulse;
  if ((!flashes && !navigated) || (!changed && !isAdded && !navigated) || element == null || reduced) return;
  const color = getComputedStyle(element).getPropertyValue('--dsw-specific-bubble-highlight');
  const animation = element.animate([{ backgroundColor: color }, { backgroundColor: 'transparent' }], { duration: 700 });
  return () => { animation.cancel(); };
});
const summary = $derived((collapsed ? record?.collapsedSummary : undefined) ?? record?.summary ?? inspectorPreview(record?.value));
// React writes class="" for an empty className; Svelte would omit the attribute.
const rowClass = $derived([selected && css.selected, stickyLevel !== undefined && css.sticky, context && css.contextRow].filter(Boolean).join(' '));
const style = $derived(stickyLevel === undefined ? undefined
  : nativeControlProps({ style: { top: (stickyLevel + 1) * INSPECTOR_ROW_HEIGHT, zIndex: 9 - stickyLevel } }).style);
</script>
<tr bind:this={element} aria-selected={selected} data-inspector-context={context ? '' : undefined}
  title={context ? t('filter.context') : undefined}
  {@attach (node) => { node.setAttribute('class', rowClass); }}
  {style}><td class={css.identity}><Tooltip label={record?.identity ?? ''} side="right" portal>{#snippet children(attach, anchorEvents)}<!-- svelte-ignore a11y_no_noninteractive_tabindex --><span class={css.identityText} tabindex="0" use:attach {...anchorEvents({})}>{record?.identity}</span>{/snippet}</Tooltip></td><td style={nativeControlProps({ style: { paddingInlineStart: 8 + row.depth * 20 } }).style}>{#if branch}<button type="button" class={css.disclosure} aria-label={collapsed ? t('table.expand') : t('table.collapse')}
        aria-expanded={!collapsed} onclick={() => { toggle(row, element); }}>{collapsed ? '▸' : '▾'}</button>{/if}<button type="button" class={css.record} onclick={() => { select(row.key); }}>{record?.type}</button></td><td>{record?.location}</td>{#if showTime}<td>{record?.time === undefined ? '' : new Date(record.time).toISOString().slice(11, 23)}</td>{/if}<td><button type="button" class={css.preview} onclick={() => { select(row.key); }}>{summary}</button></td></tr>
