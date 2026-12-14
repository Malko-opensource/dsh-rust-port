<!-- Port of PixelWhale from packages/client/ui-brand-official/src/client/home-whale/PixelWhale.tsx: the home frame layer,
     a decorative canvas below the Conversation content while the blank home shows, played by primary clicks on blank
     home space inside the frame; a new active theme palette repaints it. -->
<script>
  import { untrack } from 'svelte';
  import atlasUrl from './assets/breach-atlas.webp';
  import { WHALE_ARTWORK } from '../../ported/packages/client/ui-brand-official/src/client/home-whale/artwork.ts';
  import { attachPixelWhale } from '../../ported/packages/client/ui-brand-official/src/client/home-whale/renderer.ts';
  import css from '../../ported/packages/client/ui-brand-official/src/client/home-whale/PixelWhale.module.css';

  /** Interactive descendants whose clicks belong to the control, not to blank home space. */
  const CONTROLS = 'button, a, input, textarea, select, label, [contenteditable], [role="button"], [role="dialog"], [role="menu"], [role="listbox"], [data-composer-card]';

  let { hero, useTheme, children } = $props();
  let whale;
  // A new `active` object marks a theme switch or a token override layer change.
  const palette = $derived(useTheme(theme => theme.active));

  /** The canvas attachment: the whale handle lives exactly as long as its canvas. */
  function attachCanvas(canvas) {
    whale = attachPixelWhale(canvas, WHALE_ARTWORK, atlasUrl);
    return () => { whale?.dispose(); whale = undefined; };
  }

  $effect(() => {
    void palette;
    untrack(() => { whale?.redraw(); });
  });

  /**
   * Whether a click on the frame is a primary click on blank home space: inside the frame, outside any control, and
   * not ending a text selection made inside the frame (a selection elsewhere in the document does not block playback).
   */
  function isBlankClick(event) {
    const target = event.target instanceof Element ? event.target : event.target.parentElement;
    const frame = event.currentTarget;
    const selection = window.getSelection();
    return event.button === 0
      && frame.contains(target)
      && target.closest(CONTROLS) === null
      && !(selection !== null && !selection.isCollapsed && frame.contains(selection.anchorNode));
  }

  function onclick(event) {
    if (whale !== undefined && isBlankClick(event)) whale.play();
  }
</script>

<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions (decorative: the click plays the whale) -->
<div class={css.layer} {onclick}>{#if hero}<canvas {@attach attachCanvas} class={css.canvas} data-home-whale="" aria-hidden="true"></canvas>{/if}{@render children?.()}</div>
