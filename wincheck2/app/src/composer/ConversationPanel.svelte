<!-- Port of ConversationPanel (packages/client/ui-conversation/src/client/skeleton/ConversationPanel.tsx): the root
     `main` entry keyed 'conversation'. The Session binding belongs to its `main.conversation` child. -->
<script>
  import ForwardSlot from '../ForwardSlot.svelte';
  let {renderSlot} = $props();
</script>
<ForwardSlot request={renderSlot('main.conversation', {})} />
