<!-- Port of ConversationRoot / ConversationMainPanel (packages/client/ui-conversation/src/client/skeleton/
     ConversationRoot.tsx, ConversationMainPanel.tsx): the `main.conversation` entry. It renders the
     `conversation.header` slot and the `conversation.content` Factory for the current Session (variant 'main') with the
     hero / settling phase the original derives. The product has no Conversation store, so the phase reads the Session
     snapshot with no active view targets (EMPTY_CONVERSATION_SNAPSHOT). The main occurrence fills the content's
     `widthControls` local slot with ConversationWidthControls, the draggable width handles (ConversationMainPanel.tsx:
     6, :46-48). -->
<script>
  import ForwardSlot from '../ForwardSlot.svelte';
  import FactoryOutlet from '../FactoryOutlet.svelte';
  import {conversationPhase, EMPTY_CONVERSATION_SNAPSHOT} from '../client-modules/packages/client/ui-conversation/src/client/contract/snapshot.js';
  import ConversationWidthControls from './ConversationWidthControls.svelte';
  import css from '../ported/packages/client/ui-conversation/src/client/skeleton/ConversationRoot.module.css';
  const CONTENT_SLOTS = {widthControls:ConversationWidthControls};
  let {sessionId, useSession, useSessions, renderSlot, renderFactorySlot, openWorkspace} = $props();
  const absent = select => select(undefined);
  const session = $derived((useSession ?? absent)(s => s));
  const shellPhase = $derived(session === undefined ? 'blank' : conversationPhase(session, EMPTY_CONVERSATION_SNAPSHOT));
  const openState = $derived(session?.openState);
  const summaryBlank = $derived((useSessions ?? absent)(s => sessionId === undefined ? undefined : s?.byId[sessionId]?.blank));
  // ConversationMainPanel.tsx:24-34: a replaying Session hides the composer until the hero / docked choice is known.
  const settling = $derived(sessionId !== undefined && shellPhase === 'blank' && openState === 'loading' && summaryBlank !== true);
  const hero = $derived(sessionId === undefined || (shellPhase === 'blank' && (openState === 'open' || summaryBlank === true)));
  const phase = $derived(settling ? 'settling' : hero ? 'hero' : 'active');
</script>
<div class={css.root} data-phase={phase}>
  <ForwardSlot request={renderSlot('conversation.header', {})} />
  <FactoryOutlet request={renderFactorySlot('conversation.content', {variant:'main', phase, hero, onWorkspaceSelected:openWorkspace},
    {slots:CONTENT_SLOTS})} />
</div>
