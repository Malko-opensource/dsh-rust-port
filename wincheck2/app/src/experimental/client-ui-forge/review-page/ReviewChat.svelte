<!-- Port of ReviewChat in client-ui-forge/src/client/review-page/ReviewChat.tsx: the chat tab. It starts the conversation on
     first show, then embeds it under the suggested prompts, in the owner's SessionProvider and its
     'forge.review.conversation' slot (ReviewConversation, the slot's content, is not part of this file). -->
<script module>
  const PROMPTS = [
    { key: 'reviewPage.chat.prompt.review', worktree: false },
    { key: 'reviewPage.chat.prompt.test', worktree: true },
    { key: 'reviewPage.chat.prompt.checks', worktree: false },
  ];
</script>
<script>
  import { untrack } from 'svelte';
  import Button from '../../../primitives/Button.svelte';
  import ForwardSlot from '../../../ForwardSlot.svelte';
  import css from '../../../ported/packages/experimental/client-ui-forge/src/client/review-page/ReviewPage.module.css';
  let { frame, sessionId, conversation, onConversation, chat, renderSlot, SessionProvider, t } = $props();
  // Each prop by its value, so an owner's render that hands the same values on reruns nothing.
  const shownId = $derived(sessionId);
  const failed = $derived(conversation.failed);
  const reference = $derived(conversation.reference);
  // As the original's effect on [sessionId, failed, start]: a new `start` starts again while there is no conversation.
  const start = $derived(conversation.start);
  $effect(() => {
    const id = shownId, failing = failed, run = start;
    if (id === undefined && !failing) untrack(() => { void run(); });
  });
  // A picked Workspace becomes the conversation only as the latest pick, while the tab still shows the conversation the
  // pick started from.
  let picks = 0;
  let shown = untrack(() => sessionId);
  $effect.pre(() => { shown = shownId; });
  $effect(() => () => { shown = undefined; });
  const selectWorkspace = async (workspaceId, adopt) => {
    const started = shown;
    if (started === undefined) return;
    // The face, the conversation's actions and the recorder of the update the pick was made in.
    const face = chat, record = onConversation, { moveTo, markFilled } = conversation;
    picks += 1;
    const pick = picks;
    const wanted = () => shown === started && picks === pick;
    let next;
    try {
      next = await face.connectWorkspace(workspaceId);
    } catch (error) {
      if (wanted()) face.workspaceFailed(error);
      throw error;
    }
    // No await from here on, so nothing interleaves with the switch.
    if (!wanted() || next === started) return;
    moveTo(next, adopt);
    // The moved draft already names the change request.
    markFilled(next);
    face.stage(started, null);
    record(next);
  };
  const name = $derived(t('change.number', { number: frame.ref.number }));
  const request = $derived(sessionId === undefined || reference === null ? null : renderSlot('forge.review.conversation', {
    headline: t('reviewPage.chat.headline', { name: `${frame.ref.repository.name} ${name}` }),
    onWorkspaceSelected: selectWorkspace,
  }));
</script>
{#if failed}<div class={css.centered} role="status"><p class={css.emptyTitle}>{t('reviewPage.chat.unavailable')}</p></div>{:else if sessionId === undefined || reference === null}<div class={css.centered}></div>{:else}<div class={css.chat}><div class={css.chatBar}><span class={css.chatPrompts}>{#each PROMPTS as prompt (prompt.key)}<Button size="sm" variant="outline" onClick={() => {
  if (prompt.worktree) chat.requestWorktree(sessionId);
  void chat.fill(reference, { kind: 'prompt', frame, text: t(prompt.key) });
}}>{t(prompt.key)}</Button>{/each}</span><span class={css.chatActions}><Button size="sm" variant="ghost" onClick={() => {
  chat.stage(sessionId, null);
  onConversation(null);
}}>{t('reviewPage.chat.new')}</Button><Button size="sm" variant="ghost" onClick={() => { chat.openInMain(sessionId); }}>{t('reviewPage.chat.openMain')}</Button></span></div><SessionProvider session={reference}><ForwardSlot {request} /></SessionProvider></div>{/if}
