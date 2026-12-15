<!-- session-panel-mount.test.js: a root entry standing in for the product hosts of the slots ui-session-panel fills: the
     Session header's utilities (composer/ConversationSessionHeader.svelte renders 'conversation.session.header.utilities'
     with the owner {}) and the Chat view's aside layer (transcript-reasoning/ChatView.svelte renders
     'conversation.chat.aside' with the owner {} inside a [data-chat-aside] layer). -->
<script>
  import ForwardSlot from '../../../app/src/ForwardSlot.svelte';
  let { renderSlot } = $props();
</script>
<div data-header-host=""><ForwardSlot request={renderSlot('conversation.session.header.utilities', {})} /></div>
<div data-chat-aside=""><ForwardSlot request={renderSlot('conversation.chat.aside', {})} /></div>
