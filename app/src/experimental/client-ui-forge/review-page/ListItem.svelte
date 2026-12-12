<!-- Port of Item in client-ui-forge/src/client/review-page/ReviewList.tsx: one change request on up to four lines. -->
<script>
  import ChangeRequestGlyph from '../ChangeRequestGlyph.svelte';
  import { formatShortAgo } from '../format.js';
  import { reviewHint, summaryTone } from '../../../client-modules/packages/experimental/client-ui-forge/src/client/review-page/review-lists.js';
  import css from '../../../ported/packages/experimental/client-ui-forge/src/client/review-page/ReviewPage.module.css';
  let { item, filter, selected, qualified, now, onSelect, t } = $props();
  const summary = $derived(item.summary);
  const hint = $derived(reviewHint(summary, filter));
  const time = $derived(formatShortAgo(summary.updatedAt, now, t));
  const checks = $derived(summary.checksRollup === 'none' ? undefined : summary.checksRollup);
</script>
<li><button type="button" class={css.item} aria-current={selected ? 'true' : undefined} data-forge-review-item={summary.url} onclick={() => { onSelect(summary.url); }}><span class={css.itemGlyph}><ChangeRequestGlyph tone={summaryTone(summary)} {checks} size={16} /></span><span class={css.itemText}><span class={css.itemTitle}>{summary.title}</span><span class={css.itemMeta}><span class={css.itemFacts}><span class={css.itemLine}><span class={css.itemName}>{#if qualified}<span class={css.itemRepository}>{summary.ref.repository.name}</span>{/if}<span class={css.itemNumber}>{t('change.number', { number: summary.ref.number })}</span></span>{#if summary.author !== null}<span aria-hidden="true">·</span><span class={css.itemAuthor}>{summary.author.login}</span>{/if}</span>{#if hint !== undefined}<span class={css.itemHint} data-tone={hint.tone}>{t(hint.key, hint.params)}</span>{/if}</span>{#if time !== undefined}<span class={css.itemTime}>{time}</span>{/if}</span></span></button></li>
