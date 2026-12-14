<script>
// Port of TaskDock (TaskDock.tsx): the active plan beside the composer, sharing the sidebar's view store.
import Button from '../../primitives/Button.svelte';
import Tooltip from '../../primitives/Tooltip.svelte';
import { IconCloseOutlineRegular, IconRightUpOutlineRegular } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
import { formatProgress } from '../../projected-ui/packages/experimental/timeline/src/client/Progress/values.js';
import Progress from './Progress.svelte';
import { measureAll } from './tasks.js';
let { sessionId, useProjection, useStore, actions, useSettings, useSession, toggleSidebar, removeTree, t } = $props();
const view = $derived(useProjection('timeline'));
const tree = $derived(view?.trees.find(item => item.id === view.activeTreeId));
const state = $derived(useStore(value => value));
const settings = $derived(useSettings(value => value.value));
const decimals = $derived(settings?.progressDecimals ?? 2);
const segmented = $derived(settings?.segmentedProgress ?? true);
const overall = $derived(measureAll(tree?.tasks ?? [], segmented).get(null));
const draft = $derived(useSession(value => value.blank && !value.running && !value.awaitingFirstTurn && value.pendingSubmissions.length === 0));
let removing = $state(false);
let failed = $state.raw();
const removeFailed = $derived(failed?.sessionId === sessionId && failed.tree === tree?.id);
const showingTree = $derived(tree !== undefined && (state.tree ?? view?.activeTreeId) === tree.id && state.tab === 'tasks' && state.details.tasks.length === 0);
const toggle = (target) => {
  // The sidebar decision uses this render's state, as the original's closure does.
  const showing = showingTree;
  actions.update({ tree: target.id, tab: 'tasks', details: { ...state.details, tasks: [] } });
  toggleSidebar(showing);
};
const progress = $derived(overall?.progress ?? 0);
const remove = (event) => {
  event.stopPropagation();
  const id = tree.id, session = sessionId;
  removing = true;
  failed = undefined;
  void removeTree(id)
    .then(() => { actions.forgetTree(id); })
    .catch(() => { failed = { sessionId: session, tree: id }; })
    .finally(() => { removing = false; });
};
</script>
{#if view !== undefined && tree !== undefined}<section class="timeline-dock" aria-label={t('tasks')} data-current-tree={String(showingTree)}><!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions --><div class="timeline-dock-bar" data-status={overall?.status ?? 'pending'} onclick={() => { toggle(tree); }}><Tooltip label={tree.title} side="top" portal delayMs={500}>{#snippet children(attach, events)}<span class="timeline-dock-title" use:attach {...events({})}>{tree.title}</span>{/snippet}</Tooltip><Progress value={progress} status={overall?.status ?? 'pending'} label={t('progress')} {decimals} parts={overall?.parts} {t} /><span class="timeline-dock-percent">{formatProgress(progress, decimals)}%</span><Tooltip label={t('tasks')} side="top" align="end" portal delayMs={500}>{#snippet children(attach, events)}<Button size="sm" className="timeline-dock-action timeline-dock-toggle" {attach} {...events({})}><span class="timeline-dock-label timeline-dock-open">{t('openTaskTree')}</span><span class="timeline-dock-label timeline-dock-close">{t('closeTaskTree')}</span><IconRightUpOutlineRegular size={16} /></Button>{/snippet}</Tooltip>{#if draft}<Tooltip label={t(removeFailed ? 'draftRemoveFailed' : 'removeDraftTree')} side="top" portal>{#snippet children(attach, events)}<Button size="sm" className="timeline-dock-action timeline-dock-remove" aria-label={t(removeFailed ? 'draftRemoveFailed' : 'removeDraftTree')} disabled={removing} {attach} {...events({ onclick: remove })}><IconCloseOutlineRegular size={16} /></Button>{/snippet}</Tooltip>{/if}<span class="timeline-dock-highlight" aria-hidden="true"></span></div></section>{/if}
