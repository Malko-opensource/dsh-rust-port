<script>
// Port of TaskCard (TaskCard.tsx): a fixed saved receipt in the conversation; pending, rejected and older calls keep
// their ordinary tool details.
import Button from '../../primitives/Button.svelte';
import DisclosureRow from '../../primitives/DisclosureRow.svelte';
import Tooltip from '../../primitives/Tooltip.svelte';
import { IconCheckOutlineRegular, IconChevronRightOutlineRegular, IconClockOutlineRegular, IconRightUpOutlineRegular } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
import { MINUTE_MS } from '../../ported/packages/experimental/timeline/src/policy.ts';
import { formatProgress } from '../../projected-ui/packages/experimental/timeline/src/client/Progress/values.js';
import { metadataSchema } from './records.js';
import TimelineIcon from './TimelineIcon.svelte';
let { phase, block, useDisclosure, useSettings, useLocale, openTask, inspect, t } = $props();
// The host's disclosure hook is stable for the view's lifetime, like a React hook.
// svelte-ignore state_referenced_locally
const disclosure = useDisclosure();
const descriptionId = $props.id();
const locale = $derived(useLocale(value => value.active));
const decimals = $derived(useSettings(value => value.value?.progressDecimals ?? 2));
const receipt = $derived(phase !== 'result' || block.isError ? null : metadataSchema.safeParse(block.meta).data?.timeline ?? null);
const failed = $derived(phase === 'result' && block.isError);
const pending = $derived(phase !== 'result');
const text = $derived(phase === 'result' ? block.content.filter(item => item.type === 'text').map(item => item.text).join('\n') : '');
const gap = $derived(receipt?.previousAt == null ? null : receipt.at - receipt.previousAt);
const gapLabel = $derived.by(() => {
  const minutes = gap === null ? 0 : Math.floor(gap / MINUTE_MS);
  const hours = Math.floor(minutes / 60);
  const duration = minutes < 1
    ? `< 1 ${t('minutes')}`
    : [hours > 0 ? `${hours} ${t('hours')}` : '', minutes % 60 > 0 ? `${minutes % 60} ${t('minutes')}` : ''].filter(Boolean).join(' ');
  return t('taskUpdateGap', { duration });
});
const percent = value => `${formatProgress(value, decimals)}%`;
// A change that rounds to the same displayed value shows only that value.
const change = (before, after) => percent(before) === percent(after) ? percent(after) : `${percent(before)} → ${percent(after)}`;
</script>
{#snippet icon()}<TimelineIcon size={14} />{/snippet}
{#snippet collapsed()}{#if receipt !== null}<span class="timeline-tool-summary"><span>{receipt.title}</span><span>{change(receipt.before, receipt.after)}</span></span>{/if}{/snippet}
{#snippet accessory()}{#if receipt !== null}<Button size="sm" className="timeline-card-open" aria-label={t('openTaskTree')} title={t('openTaskTree')} onClick={() => { openTask(receipt.tree); }}><IconRightUpOutlineRegular size={14} /></Button>{/if}{/snippet}
<DisclosureRow className="timeline-tool-update" {icon} title={t(failed ? 'taskUpdateFailed' : phase === 'start' ? 'taskUpdatePending' : 'taskUpdate')} open={disclosure.expanded} expandable={!pending} onToggle={disclosure.toggle} running={pending} expandOnRowClick collapsedContent={receipt === null ? null : collapsed} headerAccessory={receipt === null ? null : accessory}>{#if receipt === null}<pre class={failed ? 'timeline-card-failure' : 'timeline-card-raw'}>{text}</pre>{:else}<section class="timeline-task-card" aria-label={receipt.title} data-increased={String(receipt.after > receipt.before)}><header class="timeline-card-heading"><strong title={receipt.title}><TimelineIcon size={14} /><span>{receipt.title}</span></strong><div class="timeline-card-progress" aria-label={`${t('progress')}: ${change(receipt.before, receipt.after)}`}>{#if percent(receipt.before) !== percent(receipt.after)}<strong>{formatProgress(receipt.before, decimals)}<span>%</span></strong><IconChevronRightOutlineRegular size={12} />{/if}<strong>{formatProgress(receipt.after, decimals)}<span>%</span></strong></div></header><div class="timeline-card-meta"><span>{receipt.branch}</span><span title={new Date(receipt.at).toLocaleString(locale)}><time datetime={new Date(receipt.at).toISOString()}>{new Date(receipt.at).toLocaleTimeString(locale, { hour: '2-digit', minute: '2-digit', hour12: false })}</time>{#if gap !== null && gap >= 0}{` · ${gapLabel}`}{/if}</span></div><ul class="timeline-card-tasks">{#each receipt.tasks as task, index (task.id)}<li><Tooltip label={`${task.title}\n${t(task.status)}${task.note ? ` · ${task.note}` : ''}`} side="top" portal delayMs={500}>{#snippet children(attach, events)}<button type="button" class="timeline-card-task" data-status={task.status} aria-label={`${task.title} · ${t(task.status)} · ${change(task.before, task.after)}`} use:attach {...events({ 'aria-describedby': task.note ? `${descriptionId}-${index}` : undefined, onclick: () => { openTask(receipt.tree, task.id); } })}><span class="timeline-card-status" aria-hidden="true">{#if task.status === 'done'}<IconCheckOutlineRegular size={14} />{:else if task.status === 'active'}<IconClockOutlineRegular size={14} />{:else}<span class="timeline-status-dot"></span>{/if}</span><span class="timeline-card-task-copy"><span>{task.title}</span><span id={`${descriptionId}-${index}`}>{task.note}</span></span>{#if ['blocked', 'paused', 'retired'].includes(task.status)}<span class="timeline-card-state">{t(task.status)}</span>{/if}<span class="timeline-card-task-progress">{#if percent(task.before) !== percent(task.after)}<span>{percent(task.before)}</span><IconChevronRightOutlineRegular size={10} />{/if}<span>{percent(task.after)}</span></span></button>{/snippet}</Tooltip></li>{/each}</ul>{#if receipt.total > receipt.tasks.length}<button type="button" class="timeline-card-more" onclick={() => { openTask(receipt.tree); }}>{t('taskUpdateMore', { count: receipt.total - receipt.tasks.length })}<IconRightUpOutlineRegular size={14} /></button>{/if}</section>{/if}{#if receipt === null && inspect !== undefined}<Button size="sm" className="timeline-card-inspect" onClick={inspect}>{t('details')}</Button>{/if}</DisclosureRow>
