<!-- Port of packages/client/ui-schedule/src/client/PickerPopover.tsx: one timing picker panel portaled into
     document.body, fixed below its trigger and dismissed by a pointerdown outside both. -->
<script>
  import clsx from 'clsx';
  import { useDismissOnOutsidePointer } from '../../primitives/hooks.svelte.js';
  import { createBodyPortal } from '../../primitives/popup-dom.svelte.js';
  import css from '../../ported/packages/client/ui-schedule/src/client/PickerPopover.module.css';
  let { open, anchorRef, anchorName, label, className, onClose, children } = $props();
  const panelRef = { current: null };
  useDismissOnOutsidePointer(anchorRef, () => open, value => onClose(value), panelRef);
  const bodyPortal = createBodyPortal();
</script>
<!-- The rows that open a picker declare aria-haspopup="dialog", so the panel is the dialog they announce. A click inside
     the panel belongs to the picker, not to the row that opened it (React bubbles portal events through its tree). -->
{#if open}<div bind:this={panelRef.current} class={clsx(css.panel, className)} style:position-anchor={anchorName} role="dialog" aria-label={label} onclick={(event) => { event.stopPropagation(); }} use:bodyPortal>{@render children?.()}</div>{/if}
