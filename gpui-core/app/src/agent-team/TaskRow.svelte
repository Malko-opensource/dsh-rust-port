<!-- Port of TaskRow (packages/client/ui-agent-team/src/client/TeamBoard.tsx:82-135 @ 841f76d): one task's row with its
     hover card (the Session panel's details Factory) and, when expanded, its description and owner. -->
<script>
  import FactoryOutlet from '../FactoryOutlet.svelte';
  import HoverCard from '../primitives/HoverCard.svelte';
  import StateDot from '../primitives/StateDot.svelte';
  import Tooltip from '../primitives/Tooltip.svelte';
  import { IconChevronDownOutlineRegular } from '../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import { dotStates, statusKeys } from './board.js';
  import css from '../ported/packages/client/ui-agent-team/src/client/TeamBoard.module.css';

  let { task, rootId, expanded, onToggle, renderFactorySlot, t } = $props();
  const owner = $derived(task.ownerName ?? task.ownerId ?? t('unowned'));
  const blocked = $derived(task.status === 'pending' && !task.ready);
  const detailsId = $derived(`team-task-${rootId}-${task.id}`);
  const state = $derived(blocked ? 'warning' : dotStates[task.status]);
  const status = $derived(blocked ? t('blocked') : t(statusKeys[task.status]));
</script>
{#snippet anchor()}<button type="button" class={css.taskRow} aria-expanded={expanded} aria-controls={detailsId} onclick={onToggle}><span
  class={css.glyph} role="img" aria-label={status}><StateDot {state} /></span><span class={css.subject}>{task.subject}</span><span
  class={css.chevron} aria-hidden="true"><IconChevronDownOutlineRegular size={14} /></span></button>{/snippet}
{#snippet content()}<FactoryOutlet request={renderFactorySlot('conversation.session.panel.details', {
  title: task.subject,
  lines: [t('hover.owner', { name: owner }), ...task.description ? [task.description] : []],
  status: { state, label: status },
})} />{/snippet}
<!-- An expanded row already shows its details, so its hover card stays closed. -->
<li class={css.task} data-team-task={task.id} data-status={task.status} data-expanded={String(expanded)}><HoverCard grouped
  disabled={expanded} {anchor} {content} />{#if expanded}<div class={css.details} id={detailsId} data-team-task-details="true">{#if task.description}<p
  class={css.description}>{task.description}</p>{/if}<p class={css.owner} data-team-task-owner="true"><span class={css.ownerLabel}>{`${t('owner')}: `}</span><Tooltip
  label={owner} onlyWhenClipped delayMs={500} portal side="top">{#snippet children(attach, events)}<span class={css.ownerValue} use:attach
  {...events({})}>{owner}</span>{/snippet}</Tooltip></p></div>{/if}</li>
