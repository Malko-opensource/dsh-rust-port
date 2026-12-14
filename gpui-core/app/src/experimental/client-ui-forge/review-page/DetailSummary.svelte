<!-- Port of Summary in client-ui-forge/src/client/review-page/ReviewDetail.tsx: description and activity beside the status. -->
<script>
  import Button from '../../../primitives/Button.svelte';
  import MarkdownText from '../../../primitives/MarkdownText.svelte';
  import DescriptionSkeleton from './DescriptionSkeleton.svelte';
  import ReviewActivity from './ReviewActivity.svelte';
  import ReviewStatus from './ReviewStatus.svelte';
  import { descriptionMarkdown } from '../../../client-modules/packages/experimental/client-ui-forge/src/client/review-page/review-lists.js';
  import css from '../../../ported/packages/experimental/client-ui-forge/src/client/review-page/ReviewPage.module.css';
  let { frame, snapshot, description, readActivity, addComment, onOpenChanges, onOpenCommit, now, locale, actions, coarsePointer, t } = $props();
  const labels = $derived({
    code: {
      copyLabel: t('reviewPage.markdown.copy'),
      copiedLabel: t('reviewPage.markdown.copied'),
      toolbarLabels: { codeLabel: t('reviewPage.markdown.code'), wrapLabel: t('reviewPage.markdown.wrap'), unwrapLabel: t('reviewPage.markdown.unwrap') },
    },
    footnotes: t('reviewPage.markdown.footnotes'),
  });
  const read = $derived(description.description);
  const markdown = $derived(read === null ? null : descriptionMarkdown(read.body, read.images));
  const name = $derived(t('change.number', { number: frame.ref.number }));
</script>
<!-- A submitted review or a new comment changes the activity, and each moves one of the two values of its revision. -->
<div class={css.summary}><div class={css.document}><section aria-label={t('reviewPage.description')}><h3 class={css.caption}>{t('reviewPage.description')}</h3>{#if markdown === null}{#if description.failure === null}<DescriptionSkeleton />{:else}<div class={css.notice} role="status"><span>{t('reviewPage.descriptionFailed', { message: description.failure })}</span><Button size="sm" variant="outline" onClick={description.retry}>{t('retry')}</Button></div>{/if}{:else if markdown.trim() === ''}<p class={css.muted}>{t('reviewPage.descriptionEmpty')}</p>{:else}<MarkdownText text={markdown} {labels} omitHtml />{/if}</section><ReviewActivity url={frame.url} revision={`${snapshot.updatedAt}\n${frame.reviewRevision}`} forge={frame.forge?.label ?? null} read={readActivity} comment={addComment} {onOpenChanges} {onOpenCommit} openLink={actions.openLink} {now} markdown={labels} {t} /></div><aside class={css.facts} aria-label={t('reviewPage.status')}><ReviewStatus {frame} {snapshot} {name} {now} {actions} {locale} {coarsePointer} {t} /></aside></div>
