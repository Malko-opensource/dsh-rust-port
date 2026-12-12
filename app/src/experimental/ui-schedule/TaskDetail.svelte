<!-- Port of TaskDetail from packages/client/ui-schedule/src/client/TaskDetail.tsx: one new or existing task's editable
     rule or saved deliveries, keyed by the task it shows so a new selection starts a fresh view. -->
<script>
  import TaskDetailView from './TaskDetailView.svelte';
  let props = $props();
</script>
{#key props.task === undefined ? 'new' : `task:${props.task.id}`}<TaskDetailView {...props} />{/key}
