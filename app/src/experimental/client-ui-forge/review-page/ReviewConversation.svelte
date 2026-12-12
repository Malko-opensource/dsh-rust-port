<!-- Port of ReviewConversation in client-ui-forge/src/client/review-page/ReviewChat.tsx: the shared conversation content
     (the `conversation.content` Factory, composer/ConversationContent.svelte) for the Session the chat tab shows, in its
     embedded variant with the Chat view only. The 'forge.review.conversation' slot's entry (review-mount.js). -->
<script>
  import FactoryOutlet from '../../../FactoryOutlet.svelte';
  import ReviewChatView from './ReviewChatView.svelte';
  import css from '../../../ported/packages/experimental/client-ui-forge/src/client/review-page/ReviewPage.module.css';
  let { sessionId, useSession, useConversation, useSessions, renderFactorySlot, headline, onWorkspaceSelected } = $props();
  const session = $derived(useSession(value => value));
  const conversation = $derived(useConversation(value => value));
  const active = $derived(conversation.activeTargets.size > 0 || (!session.blank && !session.awaitingFirstTurn) || session.running);
  const blankSummary = $derived(useSessions(state => state.byId[sessionId]?.blank));
  const settling = $derived(!active && !session.promptAttempted && session.openState === 'loading' && blankSummary !== true);
  const hero = $derived(!active && !session.promptAttempted && (session.openState === 'open' || blankSummary === true));
  const phase = $derived(settling ? 'settling' : hero ? 'hero' : 'active');
  // onWorkspaceSelected returns a Promise (ReviewChat's handler is async), which ConversationContent awaits.
  const request = $derived(renderFactorySlot('conversation.content', { variant: 'embedded', phase, hero, headline, onWorkspaceSelected }, {
    slots: { views: ReviewChatView },
  }));
</script>
<div class={css.conversation} data-forge-review-conversation={sessionId}>{#if request != null}<FactoryOutlet {request} />{/if}</div>
