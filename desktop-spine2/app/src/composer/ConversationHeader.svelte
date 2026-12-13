<!-- Port of ConversationHeader (packages/client/ui-conversation/src/client/skeleton/ConversationHeader.tsx): resident
     navigation before a Session exists, the Session header after. Without a Conversation store the blank test reads
     the Session snapshot with no active view targets. -->
<script>
  import ForwardSlot from '../ForwardSlot.svelte';
  import {conversationPhase, EMPTY_CONVERSATION_SNAPSHOT} from '../client-modules/packages/client/ui-conversation/src/client/contract/snapshot.js';
  import css from '../ported/packages/client/ui-conversation/src/client/skeleton/ConversationRoot.module.css';
  let {sessionId, useSession, renderSlot} = $props();
  const absent = select => select(undefined);
  const session = $derived((useSession ?? absent)(s => s));
  const blank = $derived(session === undefined
    || (session.blank && conversationPhase(session, EMPTY_CONVERSATION_SNAPSHOT) === 'blank'));
</script>
<header class={[css.header, blank && css.headerBlank]} data-window-drag><div class={css.headerLeading}
  data-conversation-header-leading=""><ForwardSlot request={renderSlot('conversation.header.leading', {})} /></div>{#if sessionId
  === undefined}<div class={css.titleRow}></div>{:else}<ForwardSlot
  request={renderSlot('conversation.session.header', {hideChrome:blank})} />{/if}</header>
