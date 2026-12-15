<!-- ConversationSessionView (skeleton/ConversationContent.tsx:9-11): the default `views` local slot of the
     `conversation.content` Factory, rendering the strict `conversation.session` slot. -->
<script>
  import ForwardSlot from '../ForwardSlot.svelte';
  let {renderSlot} = $props();
</script>
<ForwardSlot request={renderSlot('conversation.session', {})} />
