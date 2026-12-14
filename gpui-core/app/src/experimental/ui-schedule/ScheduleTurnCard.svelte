<!-- Port of packages/client/ui-schedule/src/client/ScheduleTurnCard.tsx: the tasks one Turn created, as standalone cards
     beneath its closing prose. Every turn-tail list entry renders for every Turn, so this one narrows its own Turn. -->
<script>
  import CurrentScheduleCards from './CurrentScheduleCards.svelte';
  import { selectScheduleTasks } from './schedule-turn.js';
  import css from '../../ported/packages/client/ui-schedule/src/client/ScheduleTurnCard.module.css';
  let props = $props();
  const matched = $derived(selectScheduleTasks(props));
</script>
{#if matched !== null}<div class={css.list}><CurrentScheduleCards created={matched.created} openTaskDetail={props.openTaskDetail} t={props.t} useCatalog={props.useCatalog} onRetry={props.onRetry} /></div>{/if}
