<!-- The overlay of client-ui-office-frame-forwarding/src/client/useOfficeSelection.tsx: native selection rectangles, the
     cell cursor and the graphic selection, positioned in document units scaled by --office-content-scale. -->
<script module>
  function positioned(rectangle) {
    return `left: calc(${rectangle.x}px * var(--office-content-scale)); top: calc(${rectangle.y}px * var(--office-content-scale)); `
      + `width: max(1px, calc(${rectangle.width}px * var(--office-content-scale))); height: max(1px, calc(${rectangle.height}px * var(--office-content-scale)));`;
  }
</script>
<script>
  import css from '../../ported/packages/experimental/client-ui-office-frame-forwarding/src/client/Selection.module.css';
  /** The current result of createOfficeSelection (office-selection.svelte.js). */
  let { selection } = $props();
</script>
{#if selection.overlayShown}<div class={css.selectionLayer}>{#each selection.selection as rectangle, index (index)}<div data-office-selection="true" class={css.selection} style={positioned(rectangle)}></div>{/each}{#if selection.cellCursor !== undefined}<div class={css.selectionOutline} data-office-cell-cursor="true" style={positioned(selection.cellCursor)}></div>{/if}{#if selection.graphicSelection !== undefined}<div class={css.selectionOutline} data-office-graphic-selection="true" style={positioned(selection.graphicSelection)}></div>{/if}</div>{/if}
