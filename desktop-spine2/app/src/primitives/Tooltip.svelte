<script module>
  const suppression = Symbol('tooltip suppression');
</script>
<script>
  import {createBodyPortal} from './popup-dom.svelte.js';
  import {primaryClick} from './control-dom.js';
  const toBody=createBodyPortal();
  import { getContext, setContext, onDestroy } from 'svelte';
  import { placeTooltip } from '../ported/packages/client/ui-primitives/src/client/tooltip-placement.ts';
  import { pointerModality } from '../ported/packages/client/ui-primitives/src/client/input-modality.ts';
  import css from '../ported/packages/client/ui-primitives/src/client/Tooltip.module.css';
  import ShortcutKeys from './ShortcutKeys.svelte';
  let { label, shortcutKeys, side = 'right', align = 'center', delayMs = 0, focusDelayMs = 0, gap = 8,
    disabled = false, portal = false, maxWidth, openOnClick = false, onlyWhenClipped = false, children } = $props();
  const id = $props.id();
  const announce = getContext(suppression) ?? (() => {});
  let suppressed = $state(false), pinned = $state(false), rect = $state.raw(null), bubble = $state.raw(null);
  let anchor, timer, hover = false, focus = false;
  const visible = $derived(rect !== null && !disabled);
  const resolved = $derived(rect === null ? null : typeof label === 'function' ? label() : label);
  setContext(suppression, value => { suppressed = value; });
  function attach(node) {
    anchor = node;
    return { destroy() { if (anchor === node) anchor = undefined; } };
  }
  function cancel() { clearTimeout(timer); timer = undefined; }
  function show() {
    if (disabled || !anchor) return;
    if (onlyWhenClipped && ![anchor, ...anchor.querySelectorAll('*')].some(el => el instanceof HTMLElement && el.scrollWidth > el.clientWidth)) return;
    rect = anchor.getBoundingClientRect();
    announce(true);
  }
  function after(delay) {
    cancel();
    if (delay <= 0) show();
    else timer = setTimeout(() => { timer = undefined; show(); }, delay);
  }
  function withdraw() { pinned = false; rect = null; announce(false); }
  function dismiss() { cancel(); hover = false; focus = false; withdraw(); }
  // anchorEvents(own): the anchor's handlers chained like React cloneElement (Tooltip.tsx: the child's own handler
  // runs first). own may use Svelte (onclick) or React (onClick) names. Focus uses the bubbling focusin/focusout,
  // as React onFocus/onBlur do, so focus on a control inside a wrapper anchor raises the bubble.
  function events(own = {}) {
    const described = own['aria-describedby'];
    const call = (names, e) => { for (const name of names) if (typeof own[name] === 'function') { own[name](e); return; } };
    // The child's own onClickCapture stays on the anchor (cloneElement keeps the props Tooltip does not override).
    const capture = ['onclickcapture', 'onClickCapture'].map(name => own[name]).find(value => typeof value === 'function');
    return {
      ...(capture === undefined ? {} : { onclickcapture: primaryClick(capture) }),
      'aria-describedby': openOnClick && visible ? [described, id].filter(Boolean).join(' ') : described,
      onpointerenter(e) {
        call(['onpointerenter', 'onPointerEnter'], e);
        if (e.pointerType === 'touch' || (e.pointerType === 'mouse' && !window.matchMedia('(any-hover: hover)').matches)) return;
        hover = true; after(delayMs);
      },
      onpointerleave(e) { call(['onpointerleave', 'onPointerLeave'], e); hover = false; cancel(); if (!pinned) withdraw(); },
      onpointerdown(e) { call(['onpointerdown', 'onPointerDown'], e); if (e.pointerType === 'touch' && !pinned) dismiss(); },
      // React withholds the whole cloned onClick for a secondary click or on a disabled control: the child's
      // callback and the cancel, dismiss or pin (Tooltip.tsx onClick).
      onclick: primaryClick(e => {
        call(['onclick', 'onClick'], e); focus = false; cancel();
        if (openOnClick && !disabled && !pinned) { pinned = true; show(); } else withdraw();
      }),
      onfocusin(e) { call(['onfocusin', 'onfocus', 'onFocus'], e); if (!pointerModality()) { focus = true; after(focusDelayMs); } },
      onfocusout(e) { call(['onfocusout', 'onblur', 'onBlur'], e); focus = false; cancel(); if (!hover && !pinned) withdraw(); }
    };
  }
  $effect(() => { announce(visible); return () => announce(false); });
  $effect(() => {
    if (disabled || !openOnClick) pinned = false;
    if (disabled) dismiss();
  });
  $effect(() => {
    if (!openOnClick || !visible) return;
    const outside = e => {
      if (e.target instanceof Node && !anchor?.contains(e.target) && !bubble?.contains(e.target)) dismiss();
    };
    const key = e => {
      if (e.key !== 'Escape' && e.key !== 'Tab') return;
      if (e.key === 'Escape') { e.preventDefault(); e.stopPropagation(); }
      dismiss();
    };
    document.addEventListener('pointerdown', outside);
    document.addEventListener('keydown', key, true);
    return () => { document.removeEventListener('pointerdown', outside); document.removeEventListener('keydown', key, true); };
  });
  $effect(() => {
    const el = bubble, preferred = side, alignment = align, distance = gap;
    let bounds = rect, size;
    if (!el || !bounds || suppressed || !visible) return;
    function fit() {
      if (!size) return;
      const result = placeTooltip({anchor: bounds, width: size.inlineSize, height: size.blockSize,
        viewportWidth: window.innerWidth, viewportHeight: window.innerHeight, side: preferred, align: alignment, gap: distance});
      const horizontal = result.side === 'right' || result.side === 'left';
      const dx = horizontal ? 0 : alignment === 'end' ? result.width : result.width / 2;
      const dy = horizontal ? result.height / 2 : result.side === 'top' ? result.height : 0;
      el.style.left = (result.left + dx) + 'px'; el.style.top = (result.top + dy) + 'px';
      el.dataset.side = result.side; el.style.visibility = 'visible';
    }
    const resize = () => { if (anchor) bounds = anchor.getBoundingClientRect(); fit(); };
    const observer = new ResizeObserver(entries => { size = entries[0]?.borderBoxSize[0]; fit(); });
    observer.observe(el, {box:'border-box'}); window.addEventListener('resize', resize);
    return () => { observer.disconnect(); window.removeEventListener('resize', resize); };
  });
  function relocate(node) { if (portal) return toBody(node); }
  onDestroy(cancel);
</script>

{@render children(attach, events)}{#if visible && !suppressed}
  {#key portal}
    <span bind:this={bubble} use:relocate id={openOnClick ? id : undefined} class={css.bubble}
      data-side={side} data-portal={portal || undefined} data-pinned={pinned || undefined} data-align={align}
      data-has-shortcut={shortcutKeys?.length ? true : undefined} role="tooltip"
      aria-label={shortcutKeys?.length ? [resolved, shortcutKeys.join(' ')].filter(Boolean).join(' ') : undefined}
      style:left={rect.left + 'px'} style:top={rect.top + 'px'} style:visibility="hidden"
      style:max-width={maxWidth === undefined ? undefined : 'min(' + maxWidth + 'px, calc(100vw - 24px))'}
      >{#if resolved}<span class={css.label}>{resolved}</span>{/if}{#if shortcutKeys?.length}<ShortcutKeys keys={shortcutKeys} variant="tooltip"/>{/if}</span>
  {/key}
{/if}

