<!-- Port of DetailPane in client-ui-forge/src/client/review-page/ReviewPage.tsx: the detail of the shown change request with
     the conversation the page keeps for it; quotes from the changes tab go into that conversation's draft, starting the
     conversation when there is none. The page mounts one per shown URL. -->
<script>
  import ReviewChanges from './ReviewChanges.svelte';
  import ReviewChat from './ReviewChat.svelte';
  import ReviewDetail from './ReviewDetail.svelte';
  import { createReviewConversation } from './review-conversation.svelte.js';
  let { url, read, tab, listHidden, now, locale, cardActions, conversationId, onConversation, unseenQuotes, coarsePointer, page } = $props();
  const actions = $derived(page.actions);
  const changes = $derived(page.changes);
  const chat = $derived(page.chat);
  const quoteReview = $derived(page.quoteReview);
  const quoteThread = $derived(page.quoteThread);
  const hostSettings = $derived(page.usePluginNavigation(value => value));
  const conversation = createReviewConversation(() => read.frame, () => conversationId, () => onConversation, () => chat);
  const quoteChanges = $derived.by(() => {
    const shownUrl = url, quoted = actions, review = quoteReview, thread = quoteThread;
    const quote = async (insert) => {
      const retained = await conversation.start();
      if (retained === undefined || !insert(retained.sessionId)) return false;
      quoted.quoted(shownUrl);
      return true;
    };
    return {
      ...changes,
      addReviewToInput: async selection => await quote(sessionId => review(sessionId, selection)),
      addThreadToInput: async (item, threadUrl, range) => await quote(sessionId => thread(sessionId, item, threadUrl, range)),
    };
  });
</script>
{#snippet changesTab(frame)}<ReviewChanges {frame} visible={tab === 'changes'} changes={quoteChanges} useStore={page.useStore} {actions} t={page.t} />{/snippet}
{#snippet chatTab(frame)}<ReviewChat {frame} sessionId={conversationId} {conversation} {onConversation} {chat} renderSlot={page.renderSlot} SessionProvider={page.SessionProvider} t={page.t} />{/snippet}
<ReviewDetail {url} {read} {tab} onTab={(value) => { actions.tabbed(value); }} onOpenCommit={(sha) => { actions.openedCommit(url, sha); }}
  {listHidden} onToggleList={() => { actions.toggledList(); }} onBack={() => { actions.select(null); }} {now} {locale} actions={cardActions}
  readDescription={page.readDescription} readActivity={page.readActivity} addComment={page.addComment}
  onAddHost={hostSettings ? page.openHostSettings : undefined} renderChanges={changesTab} renderChat={chatTab} {unseenQuotes} {coarsePointer} t={page.t} />
