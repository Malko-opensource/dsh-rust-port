<script>
import FixedChatConversationView from "./FixedChatConversationView.svelte";
import HostOutlet_ from "../../../../../../../../FactoryOutlet.svelte";
let { sessionId, useSession, useConversation, useSessions, renderFactorySlot, openWorkspace, } = $props();
let selectionFrame = $derived.by(() => {
  if (!$effect.tracking()) throw Error("Missing getServerSnapshot, which is required for server-rendered content. Will revert to client rendering.");
  const session = useSession(value => value);
  const conversation = useConversation(value => value);
  const active = conversation.activeTargets.size > 0
        || (!session.blank && !session.awaitingFirstTurn)
        || session.running;
  const shellPhase = active ? 'active' : session.promptAttempted ? 'engaging' : 'blank';
  const summaryBlank = useSessions(state => state.byId[sessionId]?.blank);
  const settling = (shellPhase === 'blank' && session.openState === 'loading' && summaryBlank !== true);
  const hero = shellPhase === 'blank' && (session.openState === 'open' || summaryBlank === true);
  const phase = settling ? 'settling' : hero ? 'hero' : 'active';
  return {session, conversation, active, shellPhase, summaryBlank, settling, hero, phase};
});
let {session, conversation, active, shellPhase, summaryBlank, settling, hero, phase} = $derived(selectionFrame);
</script>

{#each [selectionFrame] as currentFrame}<HostOutlet_ request={renderFactorySlot('conversation.content', { variant: 'embedded', phase, hero, onWorkspaceSelected: openWorkspace }, {
        slots: { views: FixedChatConversationView },
    })}/>{/each}
