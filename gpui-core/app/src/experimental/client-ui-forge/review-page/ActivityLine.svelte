<!-- Port of Line in client-ui-forge/src/client/review-page/ReviewActivity.tsx: one activity line; with `act`, a button. -->
<script>
  import clsx from 'clsx';
  import ActivityGlyph from './ActivityGlyph.svelte';
  import { formatAgo } from '../format.js';
  import css from '../../../ported/packages/experimental/client-ui-forge/src/client/review-page/ReviewPage.module.css';
  // `text` and `end` are snippets; `end` may also be a string.
  let { glyph, tone, text, at, end, nested = false, expanded, act, now, t } = $props();
  const className = $derived(clsx(css.activityLine, nested && css.activityNested));
</script>
{#snippet content()}<span class={css.activityGlyph} data-tone={tone}><ActivityGlyph name={glyph} /></span><span class={css.activityText}>{@render text()}</span><span class={css.activityTime}>{formatAgo(at, now, t)}</span>{#if end !== undefined}<span class={css.activityEnd}>{#if typeof end === 'string'}{end}{:else}{@render end()}{/if}</span>{/if}{/snippet}
{#if act === undefined}<div class={className} data-forge-review-line="">{@render content()}</div>{:else}<button type="button" class={className} data-forge-review-line="" aria-label={act.label} aria-expanded={expanded} onclick={act.run}>{@render content()}</button>{/if}
