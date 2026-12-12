<script lang="ts">
import clsx from 'clsx';
import { getContext, onDestroy, untrack } from 'svelte';
import css from "../ported/packages/client/ui-primitives/src/client/HoverCard.module.css";
import { writeClipboard } from "../ported/packages/client/ui-primitives/src/client/clipboard.ts";
import { overlayTopMargin } from "../ported/packages/client/ui-primitives/src/client/overlay-top-margin.ts";
import { usePointerGrace } from "../menu-hooks.svelte.js";
import { nativeControlProps, primaryClick } from "./control-dom.js";
import { hoverCardGroup } from './hover-card-group.js';
import Content from './Content.svelte';
// The card is portaled to <body>; React delivers its clicks to the anchor's owners (its portal sits in the root span).
import { createBodyPortal, logicalPointerArea, ownerBubble, ownerCapture, ownerForwarding, providePortalOwner } from './popup-dom.svelte.js';

/** Preview opacity transition and retained lifetime during dismissal. */
const PREVIEW_FADE_MS = 100;
const PREVIEW_MAX_HEIGHT = 420;
const PREVIEW_INSET = 24;
const INLINE_PREVIEW_WIDTH = 300;
const ANCHOR_GAP = 8;
const VIEWPORT_MARGIN = 8;
/** The position of every compact card: one value, so placing it again changes nothing. */
const ANCHORED = {};

/**
 * Anchor with a hover-triggered preview card; see the original HoverCard for the placement contract.
 * anchor and content are snippets or text. widthAnchorRef is a {current} ref object.
 */
let { anchor, content, openDelayMs = 500, disabled = false, grouped = false, copyText, copyLabel, copiedLabel,
  variant = 'compact', widthAnchorRef, inline = false, fitContent = false } = $props();
let compact = $derived(variant !== 'preview' && !inline);
const uid = $props.id();
let anchorName = $derived(`--dsh-hover-card-${uid.replace(/[^\w-]/g, '')}`);
let rootEl = $state(null);
let cardEl = $state(null);
let portalEl = $state(null);
let timer = null;
let copyTimer = null;
let copyHeight = null;
let copyEpoch = 0;
let copying = false;
let mounted = true;
let phase = $state('closed');
let open = $derived(phase !== 'closed');
let closing = $derived(phase === 'closing');
let pos = $state.raw(null);
let positioned = $derived(pos !== null);
let copied = $state(false);
const parentGroup = getContext(hoverCardGroup) ?? null;
let group = $derived(grouped ? parentGroup : null);
const groupOwner = Symbol('hover-card');

function clearCopied() {
  if (copyTimer !== null) {
    clearTimeout(copyTimer);
    copyTimer = null;
  }
  copyHeight = null;
  copied = false;
}
function close() {
  copyEpoch += 1;
  clearCopied();
  phase = variant === 'preview' && phase !== 'closed' ? 'closing' : 'closed';
}
const { arm: armClose, cancel: cancelClose } = usePointerGrace(() => close());
function clearTimer() {
  if (timer !== null) {
    clearTimeout(timer);
    timer = null;
  }
}
function dismissImmediately() {
  clearTimer();
  cancelClose();
  copyEpoch += 1;
  clearCopied();
  phase = 'closed';
}
// A fading preview still owns the group's visible card until it unmounts or another card replaces it.
let groupVisible = $derived(open && positioned);
$effect(() => {
  const current = group;
  if (!groupVisible || current === null) return;
  untrack(() => current.shown(groupOwner, dismissImmediately, portalEl));
  return () => { current.release(groupOwner); };
});
$effect(() => {
  if (!closing) return;
  const fade = setTimeout(() => { phase = 'closed'; }, PREVIEW_FADE_MS);
  return () => { clearTimeout(fade); };
});
// Owner disabling mid-hover (menu opened, drag started) starts dismissal.
$effect(() => {
  void variant;
  if (!disabled) return;
  untrack(() => { clearTimer(); cancelClose(); close(); });
});
onDestroy(() => {
  mounted = false;
  copyEpoch += 1;
  clearTimer();
  if (copyTimer !== null) {
    clearTimeout(copyTimer);
    copyTimer = null;
  }
});
$effect(() => {
  if (!open || (variant !== 'preview' && !inline)) return;
  const capture = inline;
  const dismiss = (event) => {
    if (event.key !== 'Escape') return;
    if (capture) event.stopPropagation();
    clearTimer();
    cancelClose();
    close();
  };
  window.addEventListener('keydown', dismiss, capture);
  return () => { window.removeEventListener('keydown', dismiss, capture); };
});

// Fixed-position from the anchor rect before paint; track the anchor while open (capture-phase scroll catches
// nested panes). The stylesheet anchors a compact card, so it needs neither the rect nor the tracking.
$effect(() => {
  const isOpen = open, isCompact = compact, kind = variant, widthRef = widthAnchorRef, fit = fitContent;
  void positioned;
  return untrack(() => {
    if (!isOpen) { pos = null; return; }
    const place = () => {
      const wrapper = rootEl;
      if (wrapper === null) return;
      if (wrapper.closest('[inert], [hidden]') !== null) {
        dismissImmediately();
        return;
      }
      if (isCompact) {
        pos = ANCHORED;
        return;
      }
      const r = wrapper.getBoundingClientRect();
      const h = cardEl?.offsetHeight ?? 0;
      if (kind === 'preview') {
        const bounds = widthRef?.current?.getBoundingClientRect() ?? r;
        const width = Math.max(0, Math.min(bounds.width - PREVIEW_INSET * 2, window.innerWidth - VIEWPORT_MARGIN * 2));
        const topMargin = overlayTopMargin(VIEWPORT_MARGIN, r, ANCHOR_GAP);
        const belowTop = Math.max(topMargin, r.bottom + ANCHOR_GAP);
        const above = Math.max(0, r.top - ANCHOR_GAP - topMargin);
        const below = Math.max(0, window.innerHeight - belowTop - VIEWPORT_MARGIN);
        const onTop = above >= Math.min(PREVIEW_MAX_HEIGHT, below);
        const maxHeight = Math.min(PREVIEW_MAX_HEIGHT, onTop ? above : below);
        pos = {
          left: Math.max(VIEWPORT_MARGIN, Math.min(bounds.left + PREVIEW_INSET, window.innerWidth - width - VIEWPORT_MARGIN)),
          top: onTop ? Math.max(topMargin, r.top - Math.min(h, maxHeight) - ANCHOR_GAP) : belowTop,
          width, maxHeight,
        };
        return;
      }
      const height = Math.max(h, cardEl?.scrollHeight ?? 0);
      const maxWidth = Math.max(0, Math.min(INLINE_PREVIEW_WIDTH, window.innerWidth - VIEWPORT_MARGIN * 2));
      const width = fit ? Math.min(cardEl?.offsetWidth ?? maxWidth, maxWidth) : maxWidth;
      const topMargin = overlayTopMargin(VIEWPORT_MARGIN, r, ANCHOR_GAP);
      const belowTop = Math.max(topMargin, r.bottom + ANCHOR_GAP);
      const above = Math.max(0, r.top - ANCHOR_GAP - topMargin);
      const below = Math.max(0, window.innerHeight - belowTop - VIEWPORT_MARGIN);
      const onTop = height > below && above > below;
      const maxHeight = onTop ? above : below;
      const left = Math.max(VIEWPORT_MARGIN, Math.min(r.left, window.innerWidth - width - VIEWPORT_MARGIN));
      const top = onTop ? r.top - ANCHOR_GAP - Math.min(height, maxHeight) : belowTop;
      const bridgeTop = onTop ? top + Math.min(height, maxHeight) : r.bottom;
      const bridgeLeft = Math.min(r.left, left);
      pos = {
        left, top, ...fit ? {} : { width }, maxWidth, maxHeight,
        bridge: {
          left: bridgeLeft, top: bridgeTop,
          width: Math.max(r.right, left + width) - bridgeLeft,
          height: Math.max(0, (onTop ? r.top : top) - bridgeTop),
        },
      };
    };
    place();
    // Observe only the anchor's ancestors: an offscreen drawer can hide without resizing its retained row.
    const visibility = new MutationObserver(place);
    for (let ancestor = rootEl?.parentElement; ancestor != null; ancestor = ancestor.parentElement) {
      visibility.observe(ancestor, { attributes: true, attributeFilter: ['inert', 'hidden'] });
    }
    const observer = !isCompact && typeof ResizeObserver !== 'undefined' ? new ResizeObserver(place) : null;
    for (const element of [cardEl, rootEl, widthRef?.current]) {
      if (element !== null && element !== undefined) observer?.observe(element);
    }
    if (!isCompact) {
      window.addEventListener('scroll', place, true);
      window.addEventListener('resize', place);
    }
    return () => {
      observer?.disconnect();
      visibility.disconnect();
      window.removeEventListener('scroll', place, true);
      window.removeEventListener('resize', place);
    };
  });
});

async function copy(text) {
  if (copied || copying) return;
  copying = true;
  const epoch = copyEpoch;
  const accepted = await writeClipboard(text);
  copying = false;
  const card = cardEl;
  if (!accepted || !mounted || epoch !== copyEpoch || card === null) return;
  const height = card.offsetHeight;
  copyHeight = height > 0 ? height : null;
  copied = true;
  copyTimer = setTimeout(clearCopied, 1000);
}

let copyable = $derived(copyText !== undefined);
function dismissFromAnchor(event) {
  // Portal content does not activate the anchor (React delivers it here through the tree; the DOM does not).
  if (portalEl?.contains(event.target)) return;
  clearTimer();
  cancelClose();
  close();
}
function pointerEnter(event) {
  if (disabled || event.pointerType === 'touch') return;
  if (event.pointerType === 'mouse' && !window.matchMedia('(any-hover: hover)').matches) return;
  // Coming back inside during the grace (the gap, or the card itself) keeps the current card.
  cancelClose();
  if (open) { phase = 'open'; return; }
  clearTimer();
  if (group?.isWarm()) phase = 'open';
  else timer = setTimeout(() => { phase = 'open'; }, openDelayMs);
}
function pointerLeave() {
  clearTimer();
  // Leaving a closed card schedules a no-op close; only arm while open.
  if (open) armClose();
}
function focusIn(event) {
  if (!disabled && event.target.matches(':focus-visible')) { cancelClose(); phase = 'open'; }
}
function focusOut(event) {
  if (!rootEl?.contains(event.relatedTarget)) { clearTimer(); cancelClose(); close(); }
}
function cardClick(event) {
  const selection = window.getSelection();
  if (selection !== null && !selection.isCollapsed) {
    for (let i = 0; i < selection.rangeCount; i += 1) {
      if (selection.getRangeAt(i).intersectsNode(event.currentTarget)) return;
    }
  }
  void copy(copyText);
}
function cardKey(event) {
  if (event.key !== 'Enter' && event.key !== ' ') return;
  event.preventDefault();
  void copy(copyText);
}
// The shared body portal: the enclosing owner (a dialog, an outer card, a row list) and the sidebar's pointer
// tracking see the card. Taken before providePortalOwner below, so the card registers with the enclosing owner.
const portal = createBodyPortal();
function toBody(node) {
  const moved = portal(node);
  return () => { moved.destroy(); };
}
// React synthesizes enter/leave across its portals: the root, this card, and every portal rendered below them (a
// nested card, a menu) are one area, so moving between them neither leaves nor enters.
const area = logicalPointerArea(event => { pointerEnter(event); }, () => { pointerLeave(); });
// React runs the root's onPointerDownCapture/onClickCapture for events in any portal rendered below it (a menu or
// tooltip in the card or anchor, a nested hover card): such portals register here and the handler listens on them
// (dismissFromAnchor ignores events in this card's own portal).
// An inline card's onFocus/onBlur on the root also run for focus moving in those portals (onBlur keeps the DOM test
// currentTarget.contains(relatedTarget), so focus leaving them for the page closes the card). They bubble: after the
// portal's own handlers, and not when one of those stopped the event.
const portalFocusIn = ownerBubble(event => { if (inline) focusIn(event); });
const portalFocusOut = ownerBubble(event => { if (inline) focusOut(event); });
providePortalOwner(node => {
  const capture = ownerCapture(dismissFromAnchor);
  node.addEventListener('pointerdown', capture, true);
  node.addEventListener('click', capture, true);
  node.addEventListener('focusin', portalFocusIn);
  node.addEventListener('focusout', portalFocusOut);
  const release = area.member(node);
  return () => {
    release();
    node.removeEventListener('pointerdown', capture, true); node.removeEventListener('click', capture, true);
    node.removeEventListener('focusin', portalFocusIn); node.removeEventListener('focusout', portalFocusOut);
    // A stopped focus event leaves this owner's runner pending; drop it with the portal.
    portalFocusIn.release(); portalFocusOut.release();
  };
});
let cardStyle = $derived(pos === null ? undefined : nativeControlProps({ style: {
  positionAnchor: compact ? anchorName : undefined,
  left: pos.left, top: pos.top, width: pos.width, maxWidth: pos.maxWidth, maxHeight: pos.maxHeight,
  minHeight: copied && copyHeight !== null ? copyHeight : undefined,
  '--dsh-hover-preview-fade': `${PREVIEW_FADE_MS}ms`,
} }).style);
</script>
<span bind:this={rootEl} class={clsx(css.root, inline && css.inline)} style={compact && open ? nativeControlProps({ style: { anchorName } }).style : undefined}
  onfocusin={inline ? focusIn : undefined} onfocusout={inline ? focusOut : undefined}
  {@attach area.member}
  onpointerdowncapture={ownerCapture(dismissFromAnchor)} onclickcapture={ownerCapture(dismissFromAnchor)}
><Content node={anchor} />{#if open && copyable}<span class={css.status} role="status">{copied ? copiedLabel : ''}</span>{/if}{#if open && pos !== null}<span {@attach toBody} {@attach area.member} bind:this={portalEl} class={css.portal}
  onfocusin={inline ? focusIn : undefined} onfocusout={inline ? focusOut : undefined}
  onpointerovercapture={parentGroup ? event => parentGroup.pointerOver(event) : undefined}
  onpointeroutcapture={parentGroup ? event => parentGroup.pointerOut(event) : undefined}
  {...ownerForwarding(() => rootEl)}
>{#if pos.bridge !== undefined}<span class={css.bridge} style={nativeControlProps({ style: pos.bridge }).style} data-hovercard-bridge="" aria-hidden="true"></span>{/if}<!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_static_element_interactions, a11y_click_events_have_key_events --><div bind:this={cardEl}
  class={clsx(css.card, compact && css.compact, variant === 'preview' && css.preview, inline && css.media, inline && fitContent && css.fitContent, copyable && css.copyable, copied && css.feedback)}
  data-closing={closing || undefined} style={cardStyle}
  role={copyable ? 'button' : undefined} tabindex={copyable ? 0 : undefined}
  aria-label={copyable ? `${copyLabel}: ${copyText}` : undefined}
  onclick={primaryClick(copyable ? cardClick : undefined)} onkeydown={copyable ? cardKey : undefined}
>{#if copied}<span class={css.copied} aria-hidden="true">{copiedLabel}</span>{:else}<Content node={content} />{/if}</div></span>{/if}</span>
