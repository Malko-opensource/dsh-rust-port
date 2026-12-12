<!-- Port of CompactDetails in client-ui-forge/src/client/review-page/ReviewList.tsx: a compact item's hover card. -->
<script>
  import { formatAgo } from '../format.js';
  import { reviewHint } from '../../../client-modules/packages/experimental/client-ui-forge/src/client/review-page/review-lists.js';
  import css from '../../../ported/packages/experimental/client-ui-forge/src/client/review-page/ReviewPage.module.css';
  let { item, filter, qualified, hosted, now, t } = $props();
  const summary = $derived(item.summary);
  const hint = $derived(reviewHint(summary, filter));
  const ago = $derived(formatAgo(summary.updatedAt, now, t));
</script>
<span class={css.compactCard}><span class={css.compactCardTitle}>{summary.title}</span><span class={css.cardMeta}>{#if hosted}<span>{item.host}</span><span aria-hidden="true">·</span>{/if}<span>{qualified ? `${summary.ref.repository.owner}/${summary.ref.repository.name}#${summary.ref.number}` : t('change.number', { number: summary.ref.number })}</span>{#if summary.author !== null}<span aria-hidden="true">·</span><span class={css.ellipsis}>{summary.author.login}</span>{/if}{#if ago !== undefined}<span aria-hidden="true">·</span><span>{ago}</span>{/if}</span>{#if hint !== undefined}<span class={css.itemHint} data-tone={hint.tone}>{t(hint.key, hint.params)}</span>{/if}</span>
