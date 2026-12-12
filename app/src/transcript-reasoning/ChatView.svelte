<!-- The 'conversation.view' chat entry: the product transcript (SessionTranscript) for the Session's shared
     conversation object, with its assistant rows and Turn tails rendered through this entry's
     'conversation.chat.node' keyed slot and its Markdown fences through 'conversation.chat.markdown.fence'. The aside
     layer (chat/ChatAside.tsx, ChatView.tsx:246) renders the 'conversation.chat.aside' occupant once per Chat View, beside
     the transcript, in the original's zero-height layer whose geometry is CSS only (ChatView.module.css .asideSlot). -->
<script>
  import SessionTranscript from '../SessionTranscript.svelte';
  import {conversationSession} from '../composer/conversation-session.js';
  import ForwardSlot from '../ForwardSlot.svelte';
  import {untrack} from 'svelte';
  import css from '../ported/packages/client/ui-chat/src/client/chat/ChatView.module.css';
  let {sessionId, renderSlot, renderFactorySlot} = $props();
  // User text renders through the `conversation.user.text` Factory (UserContent.tsx:48).
  const renderUserText = $derived(renderFactorySlot === undefined ? undefined : owner => renderFactorySlot('conversation.user.text', owner));
  const shared = $derived(conversationSession(sessionId));
  const renderChatNode = (key, owner, fallback) => renderSlot('conversation.chat.node', owner, {entryKey:key, fallback});
  // The flow's fence Slot (ChatView.tsx:118-122): keyed by the fence's language word around the plain code block.
  const renderFence = (fence, children) => renderSlot('conversation.chat.markdown.fence', fence, {entryKey:fence.lang, children});
  // Rendered once: transcript updates do not re-render the aside (ChatAside is memoized on the stable renderSlot).
  const aside = untrack(() => renderSlot('conversation.chat.aside', {}));
</script>
<div class={css.asideSlot} data-chat-aside=""><ForwardSlot request={aside} /></div>
{#if shared?.transcript}
  <SessionTranscript {...shared.transcript} conversation={shared} {renderChatNode} {renderFence} {renderUserText} />
{/if}
