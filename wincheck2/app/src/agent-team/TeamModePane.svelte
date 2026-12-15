<!-- Port of TeamModePane (packages/client/ui-agent-team/src/client/TeamModeToggle.tsx:64-69 @ 841f76d): the explanation
     and persisted Team switch for a root Session; nothing on a child Session. -->
<script>
  import RootTeamModePane from './RootTeamModePane.svelte';

  let props = $props();
  const addressedChild = $derived(props.useSession(snapshot => snapshot.subagent !== null));
  const listedChild = $derived(props.useSessions(state => state.byId[props.sessionId]?.origin === 'subagent'));
</script>
{#if !(addressedChild || listedChild)}<RootTeamModePane {...props} />{/if}
