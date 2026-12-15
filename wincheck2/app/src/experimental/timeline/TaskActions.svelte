<script>
// Port of TaskActions (TaskActions.tsx): user intent (pause/resume, priority, note) without optimistic progress edits.
import { untrack } from 'svelte';
import Button from '../../primitives/Button.svelte';
import Menu from '../../primitives/Menu.svelte';
import Tooltip from '../../primitives/Tooltip.svelte';
import { IconCheckOutlineRegular, IconChevronsUpDownOutlineRegular, IconListPenOutlineRegular, IconPauseOutlineRegular, IconPlayOutlineRegular, IconQueueOutlineRegular } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
import { CONTROL_WAIT_MS, latestControl, pendingControl } from './controls.js';
import { priorities, prioritiesOf } from './tasks.js';
let { tree, task, status, playback, request, setPriority, annotate, annotationOpen = false, t, children } = $props();
let sending = false;
let message = $state(null);
let busy = $state(false);
let menu = $state(false);
const updatedAt = $derived(task?.updatedAt ?? Math.max(tree.createdAt, ...tree.tasks.map(item => item.updatedAt)));
$effect(() => {
  status; updatedAt;
  untrack(() => { message = null; });
});
const wholePlan = $derived(task === undefined);
const parentPriority = $derived(task?.parent == null ? null : (prioritiesOf(tree.tasks).get(task.parent) ?? null));
const priority = $derived(task?.priority ?? parentPriority);
const target = $derived(task === undefined ? { kind: 'tree', tree: tree.id } : { kind: 'task', tree: tree.id, task: task.id });
const receipt = $derived(pendingControl(playback.annotations, target, playback.trees, playback.now) ?? latestControl(playback.annotations, target));
const control = $derived(receipt?.control);
const unconfirmed = $derived(control?.outcome === null);
const waiting = $derived(receipt !== undefined && unconfirmed && playback.now - receipt.createdAt < CONTROL_WAIT_MS);
const retry = $derived(unconfirmed || control?.outcome?.status === 'answered');
const available = $derived(status !== 'done' && status !== 'retired' && tree.tasks.some(item => item.status !== 'retired'));
const perform = async (operation, isPriority = false) => {
  if (sending) return;
  sending = true;
  busy = true;
  message = null;
  try {
    await operation();
  } catch {
    message = isPriority ? 'prioritySaveFailed' : 'taskRequestFailed';
  } finally {
    sending = false;
    busy = false;
  }
};
const action = $derived(retry ? control.action : status === 'active' ? 'pause' : 'resume');
const requesting = $derived(status !== 'done' && !waiting && !retry);
const text = $derived(status === 'done'
  ? t('taskCompleted')
  : waiting
    ? t(action === 'pause' ? 'pausePending' : 'resumePending')
    : retry ? t(action === 'pause' ? 'retryPause' : 'retryResume') : t(action === 'pause' ? 'pauseTask' : 'resumeTask'));
const label = $derived(wholePlan && requesting ? t(action === 'pause' ? 'pausePlan' : 'resumePlan') : text);
const tooltip = $derived(busy
  ? t('sendingTaskRequest')
  : waiting
    ? `${label} · ${t(control.delivery === 'unknown' ? 'controlDeliveryUnknown' : 'controlWaitingHint')}`
    : retry ? `${label} · ${t('controlUnconfirmedHint')}` : `${label} · ${t('taskControlsHint')}`);
const items = $derived([
  ...priorities.map(value => ({ id: value, label: anchor => priorityOption(anchor, () => value) })),
  { id: 'none', label: parentPriority === null ? t('noPriority') : `${t('inheritedPriority')}: ${parentPriority}` },
]);
</script>
{#snippet priorityOption(value)}<span class="timeline-priority-option"><span class="timeline-priority-badge" data-priority={value}>{value}</span>{t(`priority${value}`)}</span>{/snippet}
{#snippet playbackControl()}<Tooltip label={tooltip} side="top" portal>{#snippet children(attach, events)}<!-- svelte-ignore a11y_no_noninteractive_tabindex --><span class="timeline-playback-anchor" tabindex={waiting ? 0 : undefined} role={waiting ? 'group' : undefined} aria-label={waiting ? label : undefined} use:attach {...events({})}><Button className={wholePlan ? 'timeline-playback' : 'timeline-task-action'} data-action={status === 'done' ? 'done' : action} data-pending={String(waiting)} data-retry={retry ? 'true' : undefined} aria-label={label} disabled={busy || !available || waiting} onClick={() => { void perform(() => request({ action, tree, ...(task === undefined ? {} : { task }) })); }}>{#if wholePlan && waiting}<span class="timeline-playback-pending" aria-hidden="true">…</span>{:else if status === 'done'}<IconCheckOutlineRegular size={18} />{:else if action === 'pause'}<IconPauseOutlineRegular size={18} />{:else}<IconPlayOutlineRegular size={18} />{/if}{#if wholePlan}{#if retry && !waiting}<span class="timeline-playback-retry" aria-hidden="true"></span>{/if}{:else}<span>{text}</span>{/if}</Button></span>{/snippet}</Tooltip>{/snippet}
{#snippet trigger()}<Button className="timeline-task-action timeline-priority-trigger" aria-label={`${t('priority')}: ${priority ?? t('noPriority')}`} title={t('priorityHint')} aria-haspopup="menu" aria-expanded={String(menu)} disabled={busy || status === 'retired'} onClick={() => { menu = !menu; }}><IconQueueOutlineRegular size={16} /><span class="timeline-priority-title">{t('priority')}:</span><span class="timeline-priority-badge" data-priority={priority ?? 'none'}>{priority ?? t('noPriority')}</span><IconChevronsUpDownOutlineRegular size={12} /></Button>{/snippet}
<div class={wholePlan ? 'timeline-plan-controls' : 'timeline-task-controls'}>{#if wholePlan}<div class="timeline-overall" role={available ? 'group' : undefined} aria-label={available ? t('taskControls') : undefined} aria-busy={String(busy || waiting)}>{#if available}{@render playbackControl()}{/if}{@render children?.()}</div>{:else}<div class="timeline-task-grid" role="group" aria-label={t('taskControls')} aria-busy={String(busy || waiting)}><Menu open={menu} onClose={() => { menu = false; }} side="top" portal compact autoFocus className="timeline-priority-menu" selectedId={task.priority ?? 'none'} anchor={trigger} {items} onSelect={(value) => {
  menu = false;
  const next = priorities.find(item => item === value) ?? null;
  if (next !== task.priority && setPriority !== undefined) void perform(() => setPriority(next), true);
}} />{@render playbackControl()}<Button className="timeline-task-action" aria-label={t('addAnnotation')} aria-pressed={String(annotationOpen)} aria-expanded={String(annotationOpen)} disabled={busy || status === 'retired'} onClick={annotate}><IconListPenOutlineRegular size={18} /><span>{t('addAnnotation')}</span></Button></div>{/if}{#if message !== null}<small class="timeline-error" role="alert">{t(message)}</small>{/if}</div>
