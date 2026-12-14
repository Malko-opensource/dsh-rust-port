<!-- Port of Event in client-ui-forge/src/client/review-page/ReviewActivity.tsx: one activity item other than a commit. -->
<script>
  import ActivityComment from './ActivityComment.svelte';
  import ActivityLine from './ActivityLine.svelte';
  import ActivitySentence from './ActivitySentence.svelte';
  import { ACTOR, eventLine, verdictLine } from './review-activity-ui.js';
  let { item, onOpenChanges, now, markdown, t } = $props();
  const review = $derived.by(() => {
    if (item.kind !== 'review') return null;
    const { glyph, tone, text } = verdictLine(item.verdict, t);
    // A review that left comments on lines or files opens the changes tab, where they show.
    const inline = item.comments === 0 ? undefined : {
      text: `${text} · ${t('reviewPage.activity.inline', { count: item.comments })}`, open: t('reviewPage.activity.viewInChanges'),
    };
    const name = item.actor?.login ?? t('thread.deletedAuthor');
    return { glyph, tone, text: inline?.text ?? text, end: inline?.open,
      act: inline === undefined ? undefined : { label: `${inline.text.replace(ACTOR, name)}, ${inline.open}`, run: onOpenChanges } };
  });
  const line = $derived(item.kind === 'comment' || item.kind === 'review' ? null : eventLine(item, t));
</script>
{#snippet sentence(text)}<ActivitySentence {text} actor={item.actor} {t} />{/snippet}
{#if item.kind === 'comment'}<ActivityComment actor={item.actor} at={item.at} body={item.body} {now} {markdown} {t} />{:else if review !== null}<ActivityLine glyph={review.glyph} tone={review.tone} text={(anchor) => sentence(anchor, () => review.text)} at={item.at} {now} {t} end={review.end} act={review.act} />{#if item.body.trim() !== ''}<ActivityComment actor={item.actor} at={item.at} body={item.body} {now} {markdown} {t} />{/if}{:else}<ActivityLine glyph={line.glyph} text={(anchor) => sentence(anchor, () => line.text)} at={item.at} {now} {t} />{/if}
