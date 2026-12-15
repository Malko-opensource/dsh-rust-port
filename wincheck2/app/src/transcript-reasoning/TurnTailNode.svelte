<!-- The 'turn-tail' chat node (chat/register-node-renderers.ts:92-101) over TurnTail, with the Chat node contract's
     owner props: `node` (the projected turn-tail node, data = turn-tail.js tailData, location = its Turn), `useChat`
     (the Chat snapshot subset, from which TurnTailNodeView.tsx:31-39 reads whether a later chat node locks branching
     and whether the last Turn ends with reply content), `useTurnData` and `useDisclosure`. The extension chain's
     owner `turn` is the node's TurnLocation; a node outside a Turn renders nothing. `useAccess` (the Session binding's
     access hook) and `forkAt` pass through to the branch action. -->
<script>
  import TurnTail from './TurnTail.svelte';
  import {EMPTY_CHAT, endsWithResponse, hasLaterChatNode} from './turn-facts.js';
  let {node, useChat, openFile, forkAt, useAccess, renderSlot, usePerformanceUsage, t} = $props();
  const chat = select => (useChat ?? (selector => selector(EMPTY_CHAT)))(select);
  const later = $derived(chat(snapshot => hasLaterChatNode(snapshot, node.data)));
  const ends = $derived(chat(snapshot => endsWithResponse(snapshot, node.data)));
  const turn = $derived(node.location?.kind === 'turn' || node.location?.kind === 'step' ? node.location.turn : undefined);
</script>
{#if turn !== undefined}<TurnTail data={node.data} {turn} endsWithResponse={ends} hasLaterChatNode={later} {openFile} {forkAt} {useAccess}
  {renderSlot} {usePerformanceUsage} {t} />{/if}
