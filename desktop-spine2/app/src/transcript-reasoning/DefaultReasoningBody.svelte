<!-- Port of DefaultReasoningBody (packages/client/ui-chat/src/client/chat/ReasoningContent.tsx:24-26): the default
     `conversation.chat.reasoning.body` entry, rendering the official reasoning Content Factory. -->
<script>
  import FactoryOutlet from '../FactoryOutlet.svelte';
  let {text, running, renderFactorySlot} = $props();
</script>
<FactoryOutlet request={renderFactorySlot('conversation.chat.reasoning.content', {text, running})} />
