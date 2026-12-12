<!-- Port of TeamModeToggle (packages/client/ui-agent-team/src/client/TeamModeToggle.tsx:34-39 @ 841f76d): the saved Team
     state in the model menu, opening its settings without changing the mode; nothing on a child Session. -->
<script>
  import RootTeamModeSummary from './RootTeamModeSummary.svelte';

  let props = $props();
  const addressedChild = $derived(props.useSession(snapshot => snapshot.subagent !== null));
  const listedChild = $derived(props.useSessions(state => state.byId[props.sessionId]?.origin === 'subagent'));
</script>
{#if !(addressedChild || listedChild)}<RootTeamModeSummary {...props} />{/if}
