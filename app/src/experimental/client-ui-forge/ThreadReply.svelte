<!-- Port of Reply in client-ui-forge/src/client/ReviewThreads.tsx: a thread's reply field, at once or into the pending review. -->
<script>
  import Button from '../../primitives/Button.svelte';
  import SplitAction from './SplitAction.svelte';
  import TextForm from './TextForm.svelte';
  import { createWriting } from './thread-writing.svelte.js';
  import css from '../../ported/packages/experimental/client-ui-forge/src/client/ReviewThreads.module.css';
  let { thread, writes, drafting, t } = $props();
  let open = $state(false);
  $effect(() => {
    const active = open, report = drafting;
    report('reply', active);
    return () => { report('reply', false); };
  });
  const writing = createWriting(() => t);
  const send = async (text, pending) => {
    if (await writing.run(() => writes.write({ kind: 'reply', thread: thread.id, body: text, pending }))) open = false;
  };
</script>
{#snippet actionsOf(text, blank)}{#if writes.reviewStarted}<Button size="sm" variant="primary" disabled={writing.busy || blank} onClick={() => { void send(text, true); }}>{t(writing.busy ? 'review.publishing' : 'review.queue')}</Button>{:else}<SplitAction disabled={writing.busy || blank} label={t(writing.busy ? 'review.publishing' : 'thread.reply')} run={() => { void send(text, false); }} menuLabel={t('thread.replyActions')} other={writes.canReview ? t('review.startReview') : undefined} menu={() => { void send(text, true); }} />{/if}{/snippet}
{#if !open}<button type="button" class={css.replyPrompt} onclick={() => { open = true; }}>{t('thread.replyPlaceholder')}</button>{:else}<TextForm label={t('thread.replyPlaceholder')} initial="" busy={writing.busy} error={writing.error} cancel={{ label: t('review.cancel'), run: () => { open = false; } }} children={actionsOf} />{/if}
