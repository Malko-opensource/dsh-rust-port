<!-- Port of ReviewChatView in client-ui-forge/src/client/review-page/ReviewChat.tsx: the Chat view only, which the
     embedded conversation shows (the `views` local slot of the `conversation.content` Factory). -->
<script>
  import ForwardSlot from '../../../ForwardSlot.svelte';
  let { renderSlot } = $props();
</script>
<ForwardSlot request={renderSlot('conversation.session', { view: 'chat' })} />
