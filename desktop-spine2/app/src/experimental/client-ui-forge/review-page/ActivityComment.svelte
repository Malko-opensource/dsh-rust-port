<!-- Port of CommentCard in client-ui-forge/src/client/review-page/ReviewActivity.tsx: a long text starts cut short. -->
<script>
  import clsx from 'clsx';
  import MarkdownText from '../../../primitives/MarkdownText.svelte';
  import Avatar from '../Avatar.svelte';
  import { formatAgo } from '../format.js';
  import { descriptionMarkdown } from '../../../client-modules/packages/experimental/client-ui-forge/src/client/review-page/review-lists.js';
  import { longBody } from '../../../client-modules/packages/experimental/client-ui-forge/src/client/review-page/review-activity.js';
  import css from '../../../ported/packages/experimental/client-ui-forge/src/client/review-page/ReviewPage.module.css';
  let { actor, at, body, now, markdown, t } = $props();
  let open = $state(false);
  const long = $derived(longBody(body));
  const text = $derived(descriptionMarkdown(body, {}));
</script>
<div class={css.activityComment} data-forge-review-comment=""><div class={css.activityCommentHead}><Avatar author={actor} size={20} /><b class={css.activityActor}>{actor?.login ?? t('thread.deletedAuthor')}</b>{#if actor?.bot === true}<span class={css.activityTag}>{t('thread.bot')}</span>{/if}<span class={css.activityTime}>{formatAgo(at, now, t)}</span></div><div class={clsx(css.activityBody, long && !open && css.activityClamp)}><MarkdownText {text} labels={markdown} variant="compact" omitHtml /></div>{#if long}<button type="button" class={css.activityMore} aria-expanded={open} onclick={() => { open = !open; }}>{t(open ? 'thread.collapse' : 'thread.expand')}</button>{/if}</div>
