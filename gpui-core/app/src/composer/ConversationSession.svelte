<!-- The `conversation.session` entry (packages/client/ui-conversation/src/client/apply.ts:399-444,
     skeleton/DefaultConversationViews.tsx:14-46): the Session's active view inside the view area. The selected view
     is the Session's shared view selection (conversation-session.js) resolved against the registered views, Chat when
     the selection names no registered view (resolveActiveView); without a 'chat' view entry the view area renders the
     product transcript itself. `inspectCall` / `inspectRequest` are the transcript's inspection callbacks while it has
     an inspection target (its trajectory tab), absent otherwise. A blank Session renders no view (the hero shows). -->
<script>
  import ForwardSlot from '../ForwardSlot.svelte';
  import SessionTranscript from '../SessionTranscript.svelte';
  import {conversationSession} from './conversation-session.js';
  import {resolveActiveView} from '../client-modules/packages/client/ui-conversation/src/client/view-selection.js';
  import {conversationPhase, EMPTY_CONVERSATION_SNAPSHOT} from '../client-modules/packages/client/ui-conversation/src/client/contract/snapshot.js';
  import css from '../ported/packages/client/ui-conversation/src/client/skeleton/ConversationRoot.module.css';
  let {sessionId, view, renderSlot, openView, completeViewRequest, useViewSelection, useConversationViews, useInspectCall,
    useInspectRequest, useSession} = $props();
  const absent = select => select(undefined);
  const shared = $derived(conversationSession(sessionId));
  const selection = $derived(useViewSelection(value => value));
  const tabs = $derived((useConversationViews ?? absent)(value => value) ?? []);
  const active = $derived(resolveActiveView(tabs, selection?.view ?? null));
  const viewId = $derived(view ?? active?.id ?? 'chat');
  const inspectCall = $derived((useInspectCall ?? absent)(value => value));
  const inspectRequest = $derived((useInspectRequest ?? absent)(value => value));
  const session = $derived((useSession ?? absent)(s => s));
  const blank = $derived(session?.blank === true && conversationPhase(session, EMPTY_CONVERSATION_SNAPSHOT) === 'blank');
</script>
{#snippet transcript()}
  {#if shared?.transcript}<SessionTranscript {...shared.transcript} conversation={shared} />{/if}
{/snippet}
{#if !blank}
<div class={css.viewArea}>
  <ForwardSlot request={renderSlot('conversation.view', {inspectCall, inspectRequest, viewRequest:selection?.viewRequest ?? null,
    openView, completeViewRequest}, {only:viewId, fallback:viewId === 'chat' ? transcript : undefined})} />
</div>
{/if}
