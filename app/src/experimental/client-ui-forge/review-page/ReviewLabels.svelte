<!-- Port of client-ui-forge/src/client/review-page/ReviewLabels.tsx: labels on one line, folding the rest into a +N chip. -->
<script>
  import { untrack } from 'svelte';
  import Tooltip from '../../../primitives/Tooltip.svelte';
  import { CHIP_RESERVE, fittingLabels, labelStyle } from './review-labels.js';
  import css from '../../../ported/packages/experimental/client-ui-forge/src/client/review-page/ReviewPage.module.css';
  let { labels, truncated, t } = $props();
  let line = $state(null);
  // Starts at every label, as the original's state does; the effect measures after the line is drawn.
  let shown = $state(untrack(() => labels.length));
  $effect(() => {
    void labels;
    const element = line;
    if (element === null) return;
    const measure = () => {
      const items = [...element.querySelectorAll('[data-forge-label]')];
      const gap = Number.parseFloat(getComputedStyle(element).columnGap) || 0;
      const chip = element.querySelector('[data-forge-label-more]');
      shown = fittingLabels(items.map((item) => item.offsetWidth + gap), element.clientWidth, (chip?.offsetWidth ?? CHIP_RESERVE) + gap);
    };
    measure();
    const observer = new ResizeObserver(measure);
    observer.observe(element);
    return () => { observer.disconnect(); };
  });
  const hidden = $derived(labels.length - shown);
  const all = $derived(labels.map((label) => label.name).join(t('reviewPage.labelSeparator')));
</script>
{#if labels.length > 0}<span bind:this={line} class={css.labels} aria-label={t('reviewPage.labelsAll', { labels: all })} role="group">{#each labels as label, index (label.name)}<span class={css.label} style={labelStyle(label.color)} data-forge-label="" data-hidden={index >= shown ? '' : undefined} aria-hidden="true">{label.name}</span>{/each}{#if hidden > 0 || truncated}<Tooltip label={all} side="bottom" openOnClick maxWidth={360}>{#snippet children(attach, events)}<button type="button" class={css.labelMore} data-forge-label-more="" aria-label={t('reviewPage.labelsAll', { labels: all })} use:attach {...events({})}>{truncated ? t('reviewPage.labelsMoreTruncated', { count: hidden }) : t('reviewPage.labelsMore', { count: hidden })}</button>{/snippet}</Tooltip>{/if}</span>{/if}
