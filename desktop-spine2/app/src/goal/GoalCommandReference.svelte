<!-- Port of GoalCommandReference (packages/client/ui-goal/src/client/GoalCommandReference.tsx @ 841f76d): the keyed
     `conversation.user.text.node` renderer 'command'. Display-only command references; command execution stays with the
     original command input. Renders one confirmed command token without adding an activation action. -->
<script>
  import ReferenceChip from '../primitives/ReferenceChip.svelte';

  let {node, raw} = $props();
</script>

<ReferenceChip appearance="command" label={`/${node.data.name}`} title={raw} />
