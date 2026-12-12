<!-- Port of LensControl in client-ui-forge/src/client/ReviewControls.tsx: the lens above the file tree, with counts while they fit. -->
<script>
  import { untrack } from 'svelte';
  import SegmentedChoice from './SegmentedChoice.svelte';
  import { LENSES, LENS_LABEL } from './review-controls.js';
  import css from '../../ported/packages/experimental/client-ui-forge/src/client/ReviewControls.module.css';
  let { lens, counts, hideTests, choose, t, need } = $props();
  let root;
  let withCounts;
  let labelsOnly;
  let counted = $state(true);
  // A disabled lens shows no count, since hidden test files are not counted.
  const segments = $derived(LENSES.map(item => item === 'test' && hideTests
    ? { value: item, label: t(LENS_LABEL[item]), count: null, disabledTip: t('lens.testHidden') }
    : { value: item, label: t(LENS_LABEL[item]), count: counts[item], disabledTip: null }));
  const key = $derived(JSON.stringify(segments.map(segment => [segment.label, segment.count])));
  // Measured once mounted and whenever the labels or counts change; `need` is read untracked, as the original's ref.
  $effect(() => {
    void key;
    return untrack(() => {
      const element = root;
      const full = withCounts;
      const bare = labelsOnly;
      const cell = element?.parentElement;
      if (!element || !full || !bare || cell == null) return;
      let live = true;
      // Fractional widths: a segment row a fraction of a pixel short of its labels still cuts every label short.
      const width = (node) => node.getBoundingClientRect().width;
      const measure = () => {
        const available = width(element);
        // A hidden cell, such as one below the tree's breakpoint or in a hidden tab, has no width to compare.
        if (!live || available === 0) return;
        counted = width(full) <= available;
        need(Math.ceil(width(bare) + width(cell) - available));
      };
      measure();
      const observer = new ResizeObserver(measure);
      observer.observe(element);
      const fonts = document.fonts;
      fonts.addEventListener('loadingdone', measure);
      return () => {
        live = false;
        observer.disconnect();
        fonts.removeEventListener('loadingdone', measure);
      };
    });
  });
</script>
<div bind:this={root} class={css.lensFit}><SegmentedChoice label={t('lens.aria')} value={lens} {choose} {segments} sizing="content" {counted} /><div class={css.measures} aria-hidden="true" inert><div bind:this={withCounts}><SegmentedChoice label="" value={lens} {choose} {segments} sizing="content" /></div><div bind:this={labelsOnly}><SegmentedChoice label="" value={lens} {choose} {segments} sizing="content" counted={false} /></div></div></div>
