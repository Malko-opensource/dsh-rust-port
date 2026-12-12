<script>
// Port of Panel (Panel.tsx): read the shared committed view; this panel owns only viewing choices (tab, detail
// history, folds, the report ruler position).
import { untrack } from 'svelte';
import { emptyDraft } from '../../client-modules/packages/experimental/timeline/src/client/store.js';
import { defaultReportCadence } from '../../ported/packages/experimental/timeline/src/policy.ts';
import Details from './Details.svelte';
import DiscussionHistory from './DiscussionHistory.svelte';
import Schedule from './Schedule.svelte';
import TaskTree from './TaskTree.svelte';
let { sessionId, useProjection, useStore, actions, useClock, useLocale, useSettings, t, useSession, requestTask, setPriority, annotate, useTabInfo, useSelection, consumeSelection, importTree, removeTree } = $props();
const id = $props.id();
const locale = $derived(useLocale(value => value.active));
let container = $state();
let restore = null;
const view = $derived(useProjection('timeline'));
const settings = $derived(useSettings(value => value.value));
const viewState = $derived(useStore(value => value));
const now = $derived(useClock(value => value));
const playback = $derived({ annotations: view?.annotations ?? [], trees: view?.trees ?? [], now });
const running = $derived(useSession(value => value.running));
const selection = $derived(useSelection(value => (value === sessionId ? value : null)));
$effect.pre(() => {
  if (selection === null) return;
  untrack(() => {
    actions.update({ tree: null, tab: 'tasks', details: { tasks: [], timeline: [] } });
    consumeSelection();
  });
});
const tabInfo = $derived(useTabInfo());
const pages = $derived(viewState.details[viewState.tab]);
const page = $derived(pages.at(-1));
const draftKey = $derived(JSON.stringify(page?.target));
$effect(() => {
  void pages;
  untrack(() => {
    const root = container;
    const previous = restore;
    if (root === undefined || previous === null) return;
    restore = null;
    const target = previous.target;
    const control = target === null
      ? root.querySelector('[data-detail-back]')
      : [...root.querySelectorAll('[data-task-id],[data-report-id]')].find(button =>
        target.kind === 'task'
          ? button.dataset.taskId === target.task && button.dataset.treeId === target.tree
          : button.dataset.reportId === target.report);
    // Child links return inside their disclosure; focus must not change the saved time position.
    control?.closest('details')?.setAttribute('open', '');
    (root.querySelector('.timeline-detail-scroll') ?? root).scrollTop = previous.scrollTop;
    (control ?? root.querySelector('[role=tabpanel]'))?.focus({ preventScroll: true });
  });
});
const open = (target) => {
  const root = container;
  restore = { scrollTop: 0, target: null };
  actions.update({
    details: {
      ...viewState.details,
      [viewState.tab]: [...pages, { target, scrollTop: (root.querySelector('.timeline-detail-scroll') ?? root).scrollTop }],
    },
  });
};
const back = (previous) => {
  restore = previous;
  actions.update({ details: { ...viewState.details, [viewState.tab]: pages.slice(0, -1) } });
};
const tabIds = ['tasks', 'timeline'];
const annotationDraft = $derived({ draft: viewState.drafts[draftKey] ?? emptyDraft, update: (patch) => { actions.draft(draftKey, patch); } });
const onTabKeydown = (event, tab) => {
  const index = tabIds.indexOf(tab);
  const next = event.key === 'Home'
    ? tabIds[0]
    : event.key === 'End' ? tabIds[1] : event.key === 'ArrowRight' || event.key === 'ArrowLeft' ? tabIds[(index + 1) % tabIds.length] : undefined;
  if (next === undefined) return;
  event.preventDefault();
  const list = event.currentTarget.parentElement;
  actions.update({ tab: next });
  list?.querySelector(`[data-tab="${next}"]`)?.focus();
};
</script>
<div class="dsh-timeline" data-detail={page?.target.kind} bind:this={container} data-timeline-dock-open={String(tabInfo.sidebar.expanded && tabInfo.tab.visible)}><header class="timeline-panel-header"><span><strong>{t('title')}</strong><small>{t('guide')}</small></span></header><div class="timeline-tabs" role="tablist" aria-label={t('title')}>{#each tabIds as tab (tab)}<button id={`${id}-${tab}`} data-tab={tab} role="tab" type="button" aria-selected={String(viewState.tab === tab)} aria-controls={`${id}-content`} tabindex={viewState.tab === tab ? 0 : -1} onclick={() => { actions.update({ tab }); }} onkeydown={event => onTabKeydown(event, tab)}>{t(tab === 'tasks' ? 'tasks' : 'reports')}{#if tab === 'timeline' && view !== undefined}<span class="timeline-tab-count" aria-hidden="true">{view.reports.filter(report => report.source !== 'no-activity').length}</span>{/if}</button>{/each}</div>{#if view === undefined}<p role="status">{t('loading')}</p>{:else}<!-- svelte-ignore a11y_no_noninteractive_tabindex --><div role="tabpanel" id={`${id}-content`} aria-labelledby={`${id}-${viewState.tab}`} tabindex={0}>{#if page !== undefined}<Details {locale} {view} target={page.target} decimals={settings?.progressDecimals ?? 2} back={() => { back(page); }} {open} {requestTask} {playback} {setPriority} {annotate} {annotationDraft} {t} />{:else if viewState.tab === 'tasks'}<TaskTree {sessionId} {view} state={viewState} {now} decimals={settings?.progressDecimals ?? 2} segmented={settings?.segmentedProgress ?? true} update={actions.update} toggle={actions.toggle} openTask={(tree, task) => { open({ kind: 'task', tree, task }); }} {requestTask} {playback} {running} {importTree} removeTree={async (tree) => {
  const result = await removeTree(tree);
  actions.forgetTree(tree);
  return result;
}} {t} />{:else}{#if settings?.reportsEnabled === false}<p class="timeline-notice" role="status">{t('reportsDisabled')}</p>{/if}{#if view.error}<p class="timeline-error" role="alert">{`${t('failed')} ${view.error}`}</p>{/if}<Schedule {locale} cadence={settings ?? defaultReportCadence} {view} state={viewState} {now} update={actions.update} openReport={(report) => { open({ kind: 'report', report }); }} {t} />{/if}{#if page === undefined}<DiscussionHistory {locale} {view} open={viewState.historyOpen} onToggle={(historyOpen) => { actions.update({ historyOpen }); }} {t} />{/if}</div>{/if}</div>
