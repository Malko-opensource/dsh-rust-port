<!-- Port of ChangeHeader in client-ui-forge/src/client/ChangesTab.tsx: the change request view's header, with its state,
     title, number, commit picker, review button, and the action that opens it on the code host. -->
<script>
  import Button from '../../primitives/Button.svelte';
  import Tooltip from '../../primitives/Tooltip.svelte';
  import { numberOf, TONE_LABEL, toneOf } from '../../client-modules/packages/experimental/client-ui-forge/src/client/status.js';
  import ChangeRequestGlyph from './ChangeRequestGlyph.svelte';
  import ForgeGlyph from './ForgeGlyph.svelte';
  import css from '../../ported/packages/experimental/client-ui-forge/src/client/ChangesTab.module.css';
  // `commitMenu` is a snippet: the commit picker left of the review button.
  let { url, entry, openLink, commitMenu, reviewCount, reviewDisabled, onReview, t } = $props();
  const snapshot = $derived(entry?.snapshot ?? null);
  const number = $derived(numberOf(entry ?? { ref: null, url }));
  const tone = $derived(toneOf(snapshot));
  const href = $derived(snapshot === null ? url : snapshot.url);
</script>
<div class={css.header}><ChangeRequestGlyph {tone} label={t('change.stateAria', { state: t(TONE_LABEL[tone]) })} /><span class={css.headerTitle}>{snapshot === null ? url : snapshot.title}</span>{#if number !== null}<span class={css.headerNumber}>{t('change.number', { number })}</span>{/if}<span class={css.headerEnd}>{@render commitMenu?.()}<Button size="sm" variant="outline" className={css.headerAction} disabled={reviewDisabled} onClick={onReview}>{t('review.submit')}{reviewCount > 0 ? ` (${reviewCount})` : ''}</Button></span><Tooltip label={t('change.viewOn')} side="bottom" delayMs={500}>{#snippet children(attach, events)}<button type="button" class={css.tool} aria-label={t('change.viewOn')} use:attach {...events({ onclick: () => { openLink(href); } })}><ForgeGlyph forge={entry?.forge?.forge ?? null} /></button>{/snippet}</Tooltip></div>
