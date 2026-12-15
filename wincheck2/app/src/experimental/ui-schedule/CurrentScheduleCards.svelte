<!-- Port of packages/client/ui-schedule/src/client/ScheduleTurnCard.tsx CurrentScheduleCards: created-task cards
     reconciled against the authoritative Host catalog. -->
<script>
  import { untrack } from 'svelte';
  import ScheduleCreateCard from './ScheduleCreateCard.svelte';
  import { scheduleCreateCardModel } from './schedule-create-card.js';
  import { SCHEDULE_CREATE_TOOL } from './schedule-turn.js';
  let { created, openTaskDetail, t, useCatalog, onRetry } = $props();
  const catalog = $derived(useCatalog(snapshot => snapshot));
  // Only a read issued after the cards appeared can state that one is gone, so this tail requests that read itself; the
  // ordinal is the request the source had issued at mount (the original's useRef(catalog.readRequest).current).
  const requestAtMount = untrack(() => catalog.readRequest);
  const retry = $derived(onRetry);
  $effect(() => { const call = retry; untrack(() => { void call(requestAtMount); }); });
  const records = $derived(catalog.settled && catalog.readSettled > requestAtMount ? catalog.records : undefined);
  /** The props of one card (the original's cardProps): the fields the Turn tail supplies. */
  const cardProps = (block, current) => ({
    callId: block.callId,
    toolName: SCHEDULE_CREATE_TOOL,
    block,
    openTaskDetail,
    t,
    ...(current === undefined ? {} : { currentTask: current }),
  });
  const currentOf = (block) => {
    const task = scheduleCreateCardModel(block, SCHEDULE_CREATE_TOOL).task;
    return task === undefined || records === undefined ? undefined : records.find(record => record.id === task.id) ?? null;
  };
</script>
{#each created as block (block.callId)}<ScheduleCreateCard {...cardProps(block, currentOf(block))} />{/each}
