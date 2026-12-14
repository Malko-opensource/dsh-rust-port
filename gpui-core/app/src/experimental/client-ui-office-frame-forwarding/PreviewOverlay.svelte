<!-- The overlay of client-ui-office-frame-forwarding/src/client/usePreviewInteraction.tsx: the selection layer and the
     read-only textarea that takes keyboard focus, copy, and refuses paste and cut. -->
<script>
  import css from '../../ported/packages/experimental/client-ui-office-frame-forwarding/src/client/Selection.module.css';
  import SelectionOverlay from './SelectionOverlay.svelte';
  /** The current result of createPreviewInteraction (preview-interaction.svelte.js), and the translator. */
  let { interaction, t } = $props();
  // The textarea ref, set when it is created and cleared when it goes, as React's.
  const ref = (node) => {
    const input = interaction.input;
    input.current = node;
    return () => { if (input.current === node) input.current = null; };
  };
</script>
<SelectionOverlay selection={interaction} />{#if interaction.inputShown}<textarea {@attach ref} class={css.input}
  aria-label={t('selection')} readonly onpaste={(event) => { event.preventDefault(); }} oncut={(event) => { event.preventDefault(); }}
  oncopy={interaction.copy}></textarea>{/if}
