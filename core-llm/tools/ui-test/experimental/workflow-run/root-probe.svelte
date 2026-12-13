<!-- Root owner for the ui-workflow-run registration test: renders the Chat target's workflow-run Node through the keyed
     `conversation.chat.node` slot (entry key 'workflow-run'), as a Chat flow seat does for each projected Node
     (ui-chat ChatNodeSeat.tsx), with the Node passed as its owner prop. -->
<script>
  import ForwardSlot from '../../../../app/src/ForwardSlot.svelte';
  let {renderSlot, useNode} = $props();
  const node = $derived(useNode(value => value));
</script>
{#if node}<div data-probe-chat=""><ForwardSlot request={renderSlot('conversation.chat.node', {node}, {entryKey:'workflow-run'})} /></div>{/if}
