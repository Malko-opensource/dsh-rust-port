<!-- Port of packages/client/ui-message-feedback/src/client/MessageFeedbackActions.tsx (MessageFeedbackActions).
     Per-message feedback controls: the Like/Dislike pair inside the assistant message's IconActions row, between copy
     and branch. Either rating opens the Session's feedback dialog, whose submission records that judgment with its
     category and text. Clicking the recorded rating retracts it. A recorded rating shows the filled glyph so the signal
     survives a pointer leaving the row. Rendered only while the current Peer may record message feedback in this
     Session (the original's inner FeedbackRatingButtons is FeedbackRatingButtons.svelte; its state lives and dies with
     that access answer, as in React). -->
<script>
  import FeedbackRatingButtons from './FeedbackRatingButtons.svelte';
  /** The owner's message identity, the injected verbs, the shared feedback hook, and the Session access Hook. */
  let props = $props();
  const allowed = $derived(props.useAccess('messageFeedback/put'));
</script>
{#if allowed}<FeedbackRatingButtons {...props} />{/if}
