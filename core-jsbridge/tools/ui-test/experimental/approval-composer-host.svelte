<!-- Test host for the `conversation.composer` chain, standing in for ConversationContent (ui-conversation
     skeleton/ConversationContent.tsx:187-191) until app/src/composer/ConversationContent.svelte lands: a registry entry
     that declares the chain as a session child and renders it with {fallback, fallbackOnly, overlay: true} and the
     ComposerChainProps {sessionId, session, pendingInteraction}, the pending interaction read from the real UiSession. -->
<script>
  import ForwardSlot from '../../../app/src/ForwardSlot.svelte';
  let { renderSlotChain, usePendingInteractions, useCurrentSession } = $props();
  const sessionId = $derived(useCurrentSession(binding => binding.key));
  const pendingInteraction = $derived(usePendingInteractions(snapshot => sessionId === undefined ? undefined : snapshot.get(sessionId)));
</script>
{#snippet composerBar()}<div data-composer-bar=""><textarea aria-label="Composer"></textarea></div>{/snippet}
<div data-composer-seat=""><ForwardSlot request={renderSlotChain('conversation.composer', { sessionId, session: undefined, pendingInteraction },
  { fallback: composerBar, fallbackOnly: sessionId === undefined, overlay: true })} /></div>
