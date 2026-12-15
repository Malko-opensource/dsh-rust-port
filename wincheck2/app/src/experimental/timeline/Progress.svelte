<script module>
export { formatProgress, formatWeight } from '../../projected-ui/packages/experimental/timeline/src/client/Progress/values.js';
</script>
<script>
// Port of Progress (Progress.tsx): determinate progress; segmented parts expand their titles after a 500 ms hover.
import Tooltip from '../../primitives/Tooltip.svelte';
import { formatProgress } from '../../projected-ui/packages/experimental/timeline/src/client/Progress/values.js';
import { progressStates } from './tasks.js';
let { value, status, label, decimals = 2, parts, t } = $props();
const partLabels = { done: 'completedWork', active: 'activeWork', pending: 'pendingWork', blocked: 'blockedWork' };
let hovered = $state.raw(null);
let dismissed = $state(false);
const select = (part) => { hovered = part === undefined ? null : { part, expanded: false }; };
const clear = () => { hovered = null; dismissed = false; };
const segmented = $derived(parts !== undefined);
$effect(() => {
  const current = hovered;
  if (!segmented && (current !== null || dismissed)) {
    hovered = null;
    dismissed = false;
    return;
  }
  if (current === null || current.expanded || !segmented || dismissed) return;
  const timer = setTimeout(() => {
    if (hovered === current) hovered = { ...current, expanded: true };
  }, 500);
  return () => { clearTimeout(timer); };
});
const describe = (state) => {
  const part = parts?.[state];
  if (part === undefined) return '';
  const percent = state === 'done' ? formatProgress(part.fraction, decimals) : (part.fraction * 100).toFixed(decimals);
  return t(partLabels[state], { count: part.leaves, percent });
};
const breakdown = $derived(progressStates.map(describe).join('\n'));
const tooltip = $derived.by(() => {
  const part = hovered === null ? undefined : parts?.[hovered.part];
  const titles = part?.titles.slice(0, part.leaves > 6 ? 5 : 6).map(title => `- ${title.replace(/\s+/gu, ' ').trim()}`) ?? [];
  if (part !== undefined && part.leaves > 6) titles.push('- ...');
  return hovered === null ? breakdown : [describe(hovered.part), ...(hovered.expanded ? titles : [])].join('\n');
});
const work = $derived((parts?.done.fraction ?? 0) + (parts?.active.fraction ?? 0));
const tip = $derived((parts?.active.fraction ?? 0) > 0 ? 'active' : 'done');
const onkeydown = (event) => {
  if (segmented && event.key === 'Escape') {
    event.preventDefault();
    event.stopPropagation();
    hovered = null;
    dismissed = true;
  }
  if (event.key !== 'ArrowLeft' && event.key !== 'ArrowRight') return;
  const visible = progressStates.filter(state => (parts?.[state].fraction ?? 0) > 0);
  if (visible.length === 0) return;
  event.preventDefault();
  const current = hovered === null ? -1 : visible.indexOf(hovered.part);
  const direction = event.key === 'ArrowRight' ? 1 : -1;
  const index = current < 0 ? (direction === 1 ? 0 : visible.length - 1) : (current + direction + visible.length) % visible.length;
  select(visible[index]);
};
const onfocus = () => { select(progressStates.find(state => (parts?.[state].fraction ?? 0) > 0)); };
</script>
{#snippet bar(attach, events)}<!-- svelte-ignore a11y_no_noninteractive_tabindex --><div class="timeline-progress" data-status={status} data-segmented={parts === undefined ? undefined : 'true'} role="progressbar" aria-label={label} aria-valuemin={0} aria-valuemax={100} aria-valuenow={Number(formatProgress(value, decimals))} aria-valuetext={parts === undefined ? `${formatProgress(value, decimals)}%` : breakdown} tabindex={parts === undefined ? undefined : 0} aria-keyshortcuts={parts === undefined ? undefined : 'ArrowLeft ArrowRight'} use:attach {...events({ onblur: clear, onfocus })} onmouseleave={clear} {onkeydown}>{#if parts === undefined}<span style:width={`${Math.max(0, Math.min(1, value)) * 100}%`}></span>{:else}{#each progressStates as state (state)}<span data-part={state} data-tip={state === tip ? 'true' : undefined} aria-hidden="true" style:width={`${parts[state].fraction * 100}%`} onmouseenter={() => { select(state); }}></span>{/each}<span class="timeline-progress-highlight" data-flow={status === 'active' && work > 0 ? 'true' : undefined} aria-hidden="true" style:width={`${work * 100}%`}></span>{/if}</div>{/snippet}
{#if parts === undefined}{@render bar(() => {}, own => own)}{:else}<Tooltip label={tooltip} disabled={dismissed} side="top" portal maxWidth={360}>{#snippet children(attach, events)}{@render bar(attach, events)}{/snippet}</Tooltip>{/if}
