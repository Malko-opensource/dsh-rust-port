<!-- Port of TeamBoard (packages/client/ui-agent-team/src/client/TeamBoard.tsx:137-179 @ 841f76d): read-only tasks, the
     ones in progress first, then the pending ones, then the completed ones. The list shows five tasks and then the
     Session panel's fold Factory once that holds back two tasks or more; the choice is kept per Session in the
     registration's store. The Session panel owns the title and scrolling, and hides the section while this renders
     nothing. -->
<script>
  import FactoryOutlet from '../FactoryOutlet.svelte';
  import HoverCardGroup from '../primitives/HoverCardGroup.svelte';
  import StateDot from '../primitives/StateDot.svelte';
  import TaskRow from './TaskRow.svelte';
  import { FOLD_LIMIT, NO_TASKS, listOrder, visibleTasks } from './board.js';
  import css from '../ported/packages/client/ui-agent-team/src/client/TeamBoard.module.css';

  let { sessionId, useProjection, useStore, actions, renderFactorySlot, t } = $props();
  const team = $derived(useProjection('agentTeam'));
  const unfolded = $derived(useStore(state => state.unfolded));
  let expandedTaskId = $state(null);
  const ordered = $derived(team?.enabled === true ? listOrder(visibleTasks(team)) : NO_TASKS);
  const shown = $derived(Boolean(team?.enabled) && !(ordered.length === 0 && team.failure === undefined));
  // Folding holds back two tasks or more, since the fold control takes a row itself.
  const foldable = $derived(ordered.length > FOLD_LIMIT + 1);
  const tasks = $derived(foldable && !unfolded ? ordered.slice(0, FOLD_LIMIT) : ordered);
  const label = $derived(unfolded ? t('list.less') : t('list.more', { count: ordered.length - FOLD_LIMIT }));
</script>
{#if shown}<div class={css.board} data-team-panel="">{#if team.failure !== undefined}<div class={css.error} role="alert"><StateDot
  state="error" />{t('failure', { message: team.failure })}</div>{/if}{#if tasks.length > 0}<!-- Moving between rows swaps their hover cards without another dwell. --><HoverCardGroup><ul
  class={css.tasks}>{#each tasks as task (task.id)}<TaskRow {task} rootId={sessionId} expanded={expandedTaskId === task.id}
  onToggle={() => { expandedTaskId = expandedTaskId === task.id ? null : task.id; }} {renderFactorySlot} {t} />{/each}</ul></HoverCardGroup>{/if}{#if foldable}<FactoryOutlet
  request={renderFactorySlot('conversation.session.panel.fold', {
    expanded: unfolded,
    label,
    name: t('list.foldName', { label }),
    onToggle: () => { actions.unfoldedSet(!unfolded); },
  })} />{/if}</div>{/if}
