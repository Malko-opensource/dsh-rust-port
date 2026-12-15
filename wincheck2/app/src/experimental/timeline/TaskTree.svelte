<script>
// Port of TaskTree (TaskTree.tsx): expandable task hierarchy with host-native semantic status tags, tree paging,
// bulk actions and the import / export / delete transfers.
import Button from '../../primitives/Button.svelte';
import Menu from '../../primitives/Menu.svelte';
import Tag from '../../primitives/Tag.svelte';
import Tooltip from '../../primitives/Tooltip.svelte';
import { IconCheckOutlineRegular, IconChevronDownOutlineRegular, IconChevronRightOutlineRegular, IconChevronLeftOutlineRegular, IconEllipsisOutlineRegular, IconDownloadOutlineRegular, IconPlusOutlineRegular, IconTrashOutlineRegular, IconQuestionOutlineRegular } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
import { MINUTE_MS } from '../../ported/packages/experimental/timeline/src/policy.ts';
import { statusTones } from '../../ported/packages/experimental/timeline/src/client/status.ts';
import { formatProgress } from '../../projected-ui/packages/experimental/timeline/src/client/Progress/values.js';
import { formatDuration } from './periods.js';
import Progress from './Progress.svelte';
import TaskActions from './TaskActions.svelte';
import { measureAll, prioritiesOf } from './tasks.js';
import TreeTransfer from './TreeTransfer.svelte';
import { exportTree } from './tree-transfer.js';
let { sessionId, view, state: viewState, now, decimals, segmented = true, update, toggle, openTask, requestTask, playback, running, importTree, removeTree, t } = $props();
/** Whole minutes in the units of formatDuration; less than one minute reads `<1m`. */
const formatMinutes = minutes => minutes < 1 ? '<1m' : minutes < 60 ? `${minutes}m` : formatDuration(minutes * MINUTE_MS);
const menuButton = { current: null };
let menuOpen = $state(false);
let transfer = $state(null);
let deleteTarget = $state.raw();
let message = $state(null);
const tree = $derived(view.trees.find(item => item.id === (viewState.tree ?? view.activeTreeId)));
const missing = $derived(viewState.tree !== null && tree === undefined);
const treeIndex = $derived(view.trees.findIndex(item => item.id === tree?.id));
// Paging needs another tree, or a way to reach the only tree when none is shown.
const single = $derived(view.trees.length === 1 && tree !== undefined);
const previous = $derived(view.trees[treeIndex - 1]);
const next = $derived(view.trees[treeIndex + 1]);
const select = (target) => {
  update({ tree: target.id });
  menuOpen = false;
};
const measures = $derived(measureAll(tree?.tasks ?? [], segmented));
const priorities = $derived(prioritiesOf(tree?.tasks ?? []));
const parents = $derived(new Set(tree?.tasks.filter(task => task.status !== 'retired').map(task => task.parent)));
const overall = $derived(measures.get(null));
const leaves = $derived(tree?.tasks.filter(item => item.status !== 'retired' && !parents.has(item.id)) ?? []);
const done = $derived(leaves.filter(item => item.status === 'done').length);
const working = $derived(overall?.status === 'active' && running);
const observedAt = $derived(!working && tree !== undefined ? Math.max(tree.createdAt, ...tree.tasks.map(item => item.updatedAt)) : now);
const elapsed = $derived(tree === undefined ? 0 : Math.max(0, observedAt - tree.createdAt));
const remaining = $derived(overall === undefined || overall.progress <= 0 ? null : (elapsed * (1 - overall.progress)) / overall.progress);
const remainingText = $derived(remaining === null ? t('unknown') : `≈${formatMinutes(Math.max(1, Math.round(remaining / MINUTE_MS)))}`);
const estimateHint = $derived(`${t('estimateCalculated')}: ${remainingText}\n\n${t('estimateHint')}`);
const collapsed = $derived(tree !== undefined && Object.hasOwn(viewState.collapsed, tree.id) ? viewState.collapsed[tree.id] : undefined);
const items = $derived([
  ...(tree?.tasks.some(task => parents.has(task.id))
    ? [{ id: 'expand', label: t('expandAll'), icon: expandIcon }, { id: 'collapse', label: t('collapseAll'), icon: collapseIcon }]
    : []),
  { id: 'import', label: t('importTree'), icon: importIcon, disabled: running },
  ...(tree === undefined ? [] : [
    { id: 'export', label: t('exportTree'), icon: exportIcon },
    { id: 'remove', label: t('deleteTree'), icon: removeIcon, danger: true, disabled: running },
  ]),
]);
const onSelect = (id) => {
  menuOpen = false;
  message = null;
  if (id === 'import' || id === 'remove') {
    menuButton.current?.focus({ preventScroll: true });
    if (id === 'remove') deleteTarget = tree;
    transfer = id;
    return;
  }
  const selected = tree;
  if (id === 'export') {
    try {
      // Props may arrive as reactive proxies, which structuredClone inside the checkpoint encoder rejects.
      exportTree($state.snapshot(selected), $state.snapshot(view.annotations), sessionId);
    } catch (error) {
      message = error instanceof Error ? error.message : t('treeTransferFailed');
    }
    return;
  }
  update({
    collapsed: {
      ...viewState.collapsed,
      [selected.id]: id === 'expand' ? [] : selected.tasks.filter(task => parents.has(task.id)).map(task => task.id),
    },
  });
  menuOpen = false;
};
const transferTree = $derived(transfer === 'remove' ? (view.trees.find(item => item.id === deleteTarget?.id) ?? deleteTarget) : tree);
</script>
{#snippet expandIcon()}<IconChevronDownOutlineRegular size={16} />{/snippet}
{#snippet collapseIcon()}<IconChevronRightOutlineRegular size={16} />{/snippet}
{#snippet importIcon()}<IconPlusOutlineRegular size={16} />{/snippet}
{#snippet exportIcon()}<IconDownloadOutlineRegular size={16} />{/snippet}
{#snippet removeIcon()}<IconTrashOutlineRegular size={16} />{/snippet}
{#snippet anchor()}<Button ref={menuButton} className="timeline-icon-button" aria-label={t('treeActions')} title={t('treeActions')} aria-haspopup="menu" aria-expanded={String(menuOpen)} onClick={() => { menuOpen = !menuOpen; }}><IconEllipsisOutlineRegular size={18} /></Button>{/snippet}
{#snippet rows(parent)}{#each tree.tasks.filter(item => item.parent === parent && item.status !== 'retired') as item (item.id)}{@const measure = measures.get(item.id)}{@const nested = parents.has(item.id)}{@const expanded = !collapsed?.includes(item.id)}{@const status = measure.status}{@const priority = priorities.get(item.id) ?? null}<li><div class="timeline-task" data-status={status}>{#if nested}<button class="timeline-disclosure" aria-label={item.title} aria-expanded={String(expanded)} onclick={() => { toggle(tree.id, item.id); }}><span class="timeline-caret" data-expanded={String(expanded)}><IconChevronRightOutlineRegular size={14} /></span></button>{:else}<span class="timeline-leaf" data-status={status} aria-hidden="true">{#if status === 'done'}<IconCheckOutlineRegular size={14} />{:else}<span class="timeline-status-dot"></span>{/if}</span>{/if}<button class="timeline-task-title" data-tree-id={tree.id} data-task-id={item.id} onclick={() => { openTask(tree.id, item.id); }}><span>{item.title}</span><small><Tag tone={statusTones[status]}>{t(status)}</Tag>{#if priority !== null}<span class="timeline-priority-badge" data-priority={priority}>{priority}</span>{/if}{#if item.note}<span class="timeline-task-note">{item.note}</span>{/if}</small></button><Progress label={`${item.title} ${t('progress')}`} value={measure.progress} {status} {decimals} parts={measure.parts} {t} /><span class="timeline-percent">{formatProgress(measure.progress, decimals)}%</span></div>{#if nested && expanded}<ul>{@render rows(item.id)}</ul>{/if}</li>{/each}{/snippet}
<section class="timeline-task-tree" aria-label={t('tasks')}><nav class="timeline-tree-navigation" aria-label={t('taskTreeChoice')} data-single={single ? 'true' : undefined}>{#if !(view.trees.length === 0 || missing)}{#if !single}<Button className="timeline-icon-button" aria-label={t('previousTree')} title={t('previousTree')} disabled={previous === undefined} onClick={previous === undefined ? undefined : () => { select(previous); }}><IconChevronLeftOutlineRegular size={18} /></Button>{/if}<div class="timeline-tree-label"><div class="timeline-tree-picker"><select aria-label={t('taskTreeChoice')} value={tree?.id ?? ''} onchange={(event) => { const selected = view.trees.find(item => item.id === event.currentTarget.value); if (selected !== undefined) select(selected); }}>{#each view.trees as item (item.id)}<option value={item.id}>{item.title}</option>{/each}</select></div>{#if !single}<small>{`${treeIndex + 1} / ${view.trees.length}`}</small>{/if}</div>{#if !single}<Button className="timeline-icon-button" aria-label={t('nextTree')} title={t('nextTree')} disabled={next === undefined} onClick={next === undefined ? undefined : () => { select(next); }}><IconChevronRightOutlineRegular size={18} /></Button>{/if}{/if}<div class="timeline-tree-actions"><Menu open={menuOpen} onClose={() => { menuOpen = false; }} align="end" portal compact autoFocus {anchor} {items} {onSelect} /></div></nav>{#if message !== null}<p class="timeline-error" role="alert">{message}</p>{/if}{#key transfer}<TreeTransfer {sessionId} mode={transfer} tree={transferTree} {view} {running} {decimals} {t} close={() => { transfer = null; }} {importTree} {removeTree} imported={(id, warning) => {
  update({ tree: id, tab: 'tasks', details: { ...viewState.details, tasks: [] } });
  message = warning ? t('treeNotifyUnknown') : null;
}} removed={(warning) => { message = warning ? t('treeNotifyUnknown') : null; }} />{/key}{#if tree === undefined}<div class="timeline-empty">{#if missing}<p role="status">{t('treeUnavailable')}</p>{#if view.activeTreeId !== null}<Button variant="outline" onClick={() => { update({ tree: null }); }}>{t('openActiveTree')}</Button>{/if}{:else}<p>{t('emptyTasks')}</p><p class="timeline-muted">{t('planHint')}</p><Button variant="outline" disabled={running} title={running ? t('treeIdleRequired') : undefined} onClick={() => { transfer = 'import'; }}>{t('importTree')}</Button>{/if}</div>{:else}<div class="timeline-overview" data-status={overall?.status ?? 'pending'}><div class="timeline-overview-title"><strong>{t('progress')}</strong><Tag tone={statusTones[overall?.status ?? 'pending']}>{t(overall?.status ?? 'pending')}</Tag></div>{#key tree.id}<TaskActions {playback} {tree} status={overall?.status ?? 'pending'} request={requestTask} {t}><Progress label={t('progress')} value={overall?.progress ?? 0} status={overall?.status ?? 'pending'} {decimals} parts={overall?.parts} {t} /><strong>{formatProgress(overall?.progress ?? 0, decimals)}<span>%</span></strong></TaskActions>{/key}<div class="timeline-task-stats"><span>{`${done}/${leaves.length} ${t('leafTasks')}`}</span><span>{`${t('elapsed')}: ${formatMinutes(Math.floor(elapsed / MINUTE_MS))}`}{#if working}{' · '}<span class="timeline-eta">{`${t('remaining')}: ${remainingText}`}<Tooltip label={estimateHint} side="top" maxWidth={320} portal openOnClick>{#snippet children(attach, events)}<Button className="timeline-icon-button timeline-estimate-help" aria-label={t('estimateHelp')} {attach} {...events({})}><IconQuestionOutlineRegular size={14} /></Button>{/snippet}</Tooltip></span>{/if}</span></div></div><ul class="timeline-tasks">{@render rows(null)}</ul>{/if}</section>
