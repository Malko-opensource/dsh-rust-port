<script>
  import {nativeControlProps} from './control-dom.js';
  import { menuPopupSelector } from './modal-layer.ts';
  import IconClose from '../ported/packages/client/ui-primitives/src/client/icons/components/IconCloseOutlineRegular.svelte';
  import css from '../ported/packages/client/ui-primitives/src/client/ImageLightbox.module.css';
  let { src, alt, labels, onClose, contextMenuProps = {} } = $props();
  let closeButton=$state.raw(null);
  function portal(node) {
    node.ownerDocument.body.append(node);
    return { destroy: () => node.remove() };
  }
  $effect(() => {
    const close=onClose;
    if (!closeButton) return;
    const doc = closeButton.ownerDocument, win = doc.defaultView;
    const previous = doc.activeElement instanceof win.HTMLElement ? doc.activeElement : undefined;
    closeButton.focus();
    function keydown(event) {
      if (event.defaultPrevented || doc.activeElement?.closest(menuPopupSelector)) return;
      if (event.key === 'Escape') { event.stopPropagation(); close(); }
      if (event.key === 'Tab') { event.preventDefault(); closeButton.focus(); }
    }
    win.addEventListener('keydown', keydown, true);
    return () => { win.removeEventListener('keydown', keydown, true); previous?.focus(); };
  });
</script>
<div use:portal class={css.backdrop} role="dialog" aria-modal="true" aria-label={labels.dialog}>
  <div class={css.stage}>
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div class={css.mask} aria-hidden="true" onmousedown={onClose}></div>
    <img class={css.image} {src} {alt} {...nativeControlProps(contextMenuProps)} />
    <button bind:this={closeButton} type="button" class={css.close} aria-label={labels.close} onclick={onClose}><IconClose size={16} /></button>
  </div>
</div>
