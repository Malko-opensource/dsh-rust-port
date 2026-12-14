<!-- Port of GoalDock (packages/client/ui-goal/src/client/GoalBar.tsx:194-219 @ 841f76d): the `conversation.input.dock`
     entry 'goal'. Overlays process-local activation on the durable goal projection. -->
<script>
  import GoalBar from './GoalBar.svelte';

  let {useProjection, useGoalActivation, onEdit, onPause, onResume, onClear, t} = $props();
  const projection = $derived(useProjection('goal'));
  const goal = $derived(projection === undefined || projection === null ? projection : projection.goal);
  const goalId = $derived(goal?.id);
  const revision = $derived(goal?.revision);
  const activation = $derived(useGoalActivation(next => (
    next.id === goalId && next.revision === revision ? next.activation : undefined
  )));
</script>

<GoalBar {goal} {activation} {onEdit} {onPause} {onResume} {onClear} {t} />
