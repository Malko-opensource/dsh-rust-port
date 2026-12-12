<script>
  import {onDestroy} from 'svelte';
  import {usePointerGrace} from '../menu-hooks.svelte.js';
  import {createBodyPortal, ownerCapture, ownerForwarding} from '../primitives/popup-dom.svelte.js';
  import {overlayTopMargin} from '../ported/packages/client/ui-primitives/src/client/overlay-top-margin.ts';
  import css from '../ported/packages/client/ui-primitives/src/client/HoverCard.module.css';

  let {anchor, content, openDelayMs = 500} = $props();
  const toBody = createBodyPortal();
  const gap = 8, margin = 8, inlineWidth = 300;
  let root = $state.raw(), card = $state.raw(), position = $state.raw(null);
  let open = $state(false), dwellTimer;

  function clearDwell() {
    clearTimeout(dwellTimer);
    dwellTimer = undefined;
  }

  const {arm: armClose, cancel: cancelClose} = usePointerGrace(dismiss);

  function dismiss() {
    clearDwell();
    cancelClose();
    open = false;
    position = null;
  }

  function enter(event) {
    if (event.pointerType === 'touch') return;
    if (event.pointerType === 'mouse' && !window.matchMedia('(any-hover: hover)').matches) return;
    cancelClose();
    if (open) return;
    clearDwell();
    dwellTimer = setTimeout(() => {
      dwellTimer = undefined;
      open = true;
    }, openDelayMs);
  }

  function leave() {
    clearDwell();
    if (open) armClose();
  }

  function focus(event) {
    if (!event.target.matches(':focus-visible')) return;
    cancelClose();
    open = true;
  }

  function blur(event) {
    if (!event.currentTarget.contains(event.relatedTarget)) dismiss();
  }

  $effect(() => {
    if (!open || !root || !card) return;
    const wrapper = root, panel = card;
    function place() {
      if (wrapper.closest('[inert], [hidden]')) {
        dismiss();
        return;
      }
      const rect = wrapper.getBoundingClientRect();
      const height = Math.max(panel.offsetHeight, panel.scrollHeight);
      const width = Math.max(0, Math.min(inlineWidth, window.innerWidth - margin * 2));
      const topMargin = overlayTopMargin(margin, rect, gap);
      const belowTop = Math.max(topMargin, rect.bottom + gap);
      const above = Math.max(0, rect.top - gap - topMargin);
      const below = Math.max(0, window.innerHeight - belowTop - margin);
      const onTop = height > below && above > below;
      const maxHeight = onTop ? above : below;
      const left = Math.max(margin, Math.min(rect.left, window.innerWidth - width - margin));
      const top = onTop ? rect.top - gap - Math.min(height, maxHeight) : belowTop;
      const bridgeTop = onTop ? top + Math.min(height, maxHeight) : rect.bottom;
      const bridgeLeft = Math.min(rect.left, left);
      position = {left, top, width, maxHeight, bridge: {
        left: bridgeLeft, top: bridgeTop,
        width: Math.max(rect.right, left + width) - bridgeLeft,
        height: Math.max(0, (onTop ? rect.top : top) - bridgeTop),
      }};
    }
    function escape(event) {
      if (event.key !== 'Escape') return;
      event.stopPropagation();
      dismiss();
    }

    place();
    const visibility = new MutationObserver(place);
    for (let ancestor = wrapper.parentElement; ancestor; ancestor = ancestor.parentElement) {
      visibility.observe(ancestor, {attributes: true, attributeFilter: ['inert', 'hidden']});
    }
    const sizing = typeof ResizeObserver === 'undefined' ? null : new ResizeObserver(place);
    sizing?.observe(wrapper);
    sizing?.observe(panel);
    window.addEventListener('scroll', place, true);
    window.addEventListener('resize', place);
    window.addEventListener('keydown', escape, true);
    return () => {
      sizing?.disconnect();
      visibility.disconnect();
      window.removeEventListener('scroll', place, true);
      window.removeEventListener('resize', place);
      window.removeEventListener('keydown', escape, true);
    };
  });

  onDestroy(clearDwell);
</script>

<span bind:this={root} class={[css.root, css.inline]} role="presentation" onfocusin={focus} onfocusout={blur}
  onpointerenter={enter} onpointerleave={leave} onpointerdowncapture={dismiss} onclickcapture={ownerCapture(dismiss)}>
  {@render anchor()}
</span>
{#if open}
  <!-- Portaled to <body>; as React's HoverCard portal (rendered inside its root span) its unstopped mouse events (click,
       mousedown, contextmenu, ...) reach the owners of the link, e.g. a statistics row's toggle. -->
  <!-- svelte-ignore a11y_click_events_have_key_events -->
  <span class={css.portal} role="presentation" use:toBody onpointerenter={enter} onpointerleave={leave} {...ownerForwarding(() => root)}>
    {#if position}
      {@const {left, top, width, height} = position.bridge}
      <span class={css.bridge} data-hovercard-bridge aria-hidden="true"
        style:left={`${left}px`} style:top={`${top}px`} style:width={`${width}px`} style:height={`${height}px`}></span>
    {/if}
    <div bind:this={card} class={[css.card, css.media]}
      style:visibility={position ? undefined : 'hidden'}
      style:left={position && `${position.left}px`} style:top={position && `${position.top}px`}
      style:width={position && `${position.width}px`} style:max-height={position && `${position.maxHeight}px`}>
      {@render content()}
    </div>
  </span>
{/if}
