<!-- Port of ActionCardTail (packages/client/ui-action-cards/src/client/Card.tsx @ 841f76d): the `conversation.chat.turnTail`
     entry. It places the card admitted in a Turn after that Turn's final answer, once the Turn has ended with one: nothing
     while the Turn is open or when it ended without answer text. `turn` is the owner TurnLocation, `useProjection` the
     Session binding's keyed hook; the rest (sessionId, act, bind, useBodies, t) passes to the frame. -->
<script>
  import ActionCard from './ActionCard.svelte';
  import { decisionOf, proposalOf } from './cards.js';
  let { turn, useProjection, ...props } = $props();
  const view = $derived(useProjection('actionCards'));
  const proposal = $derived(proposalOf(view, turn.turn));
  const shown = $derived(!(proposal === undefined || turn.end === undefined || turn.data.get('turn-tail')?.closing == null));
</script>
{#if shown}<ActionCard {...props} {proposal} decision={decisionOf(view, proposal.cardId)} />{/if}
