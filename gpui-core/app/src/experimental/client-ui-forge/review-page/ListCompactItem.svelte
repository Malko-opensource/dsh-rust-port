<!-- Port of CompactItem in client-ui-forge/src/client/review-page/ReviewList.tsx: one change request on one line. -->
<script>
  import HoverCard from '../../../primitives/HoverCard.svelte';
  import MarqueeText from '../../../primitives/MarqueeText.svelte';
  import { useHoverMarquee } from '../../../primitives/marquee.svelte.js';
  import ChangeRequestGlyph from '../ChangeRequestGlyph.svelte';
  import ListCompactDetails from './ListCompactDetails.svelte';
  import { formatShortAgo } from '../format.js';
  import { summaryTone } from '../../../client-modules/packages/experimental/client-ui-forge/src/client/review-page/review-lists.js';
  import css from '../../../ported/packages/experimental/client-ui-forge/src/client/review-page/ReviewPage.module.css';
  let { item, filter, selected, qualified, hosted, now, onSelect, t } = $props();
  const summary = $derived(item.summary);
  const title = { current: null };
  const marquee = useHoverMarquee(title);
  const checks = $derived(summary.checksRollup === 'none' ? undefined : summary.checksRollup);
  const time = $derived(formatShortAgo(summary.updatedAt, now, t));
</script>
{#snippet content()}<ListCompactDetails {item} {filter} {qualified} {hosted} {now} {t} />{/snippet}
{#snippet anchor()}<button type="button" class={css.compactItem} aria-current={selected ? 'true' : undefined} data-forge-review-item={summary.url} onpointerenter={marquee.onPointerEnter} onpointerleave={marquee.onPointerLeave} onclick={() => { onSelect(summary.url); }}><span class={css.compactGlyph}><ChangeRequestGlyph tone={summaryTone(summary)} {checks} size={16} /></span><MarqueeText ref={title} className={css.compactTitle}>{summary.title}</MarqueeText>{#if time !== undefined}<span class={css.compactTime}>{time}</span>{/if}</button>{/snippet}
<li><HoverCard grouped openDelayMs={800} copyText={summary.title} copyLabel={t('reviewPage.copyTitle')} copiedLabel={t('toast.copied')} {content} {anchor} /></li>
