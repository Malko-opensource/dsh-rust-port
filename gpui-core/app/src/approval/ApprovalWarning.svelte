<!-- Port of packages/client/ui-approval/src/client/ApprovalWarning.tsx: formatted hover notice that keeps the pending
     approval unanswered (hover, keyboard focus or touch activation; nonmodal, portaled into the application document). -->
<script>
import Button from '../primitives/Button.svelte';
import Tag from '../primitives/Tag.svelte';
import MenuSurface from '../primitives/MenuSurface.svelte';
import ApprovalWarningTitleId from './ApprovalWarningTitleId.svelte';
import { isBehindModal } from '../primitives/modal-layer.ts';
import { useDismissOnOutsidePointer } from '../primitives/hooks.svelte.js';
import { usePointerGrace } from '../menu-hooks.svelte.js';
import { observeComposition } from '../ported/packages/client/ui-primitives/src/client/keyboard-composition.ts';
import { IconWarningOutlineRegular } from '../ported/packages/client/ui-primitives/src/client/icons/index.ts';
import css from '../ported/packages/client/ui-approval/src/client/ApprovalPanel.module.css';

let { warning, Portal } = $props();
let open = $state(false);
const anchor = { current: null };
const panel = { current: null };
const id = $props.id();
let titleId = $state();
const anchorName = `--dsh-approval-warning-${id.replace(/[^\w-]/g, '')}`;
useDismissOnOutsidePointer(anchor, () => open, value => { open = value; }, panel);
const { arm: armClose, cancel: cancelClose } = usePointerGrace(() => {
  if (anchor.current?.matches(':focus-visible')
    || (panel.current?.contains(document.activeElement) && document.activeElement?.matches(':focus-visible'))) return;
  open = false;
});
const show = () => {
  if (isBehindModal(anchor.current)) return;
  cancelClose();
  open = true;
};
const enter = event => {
  if (event.pointerType === 'touch' || !window.matchMedia('(any-hover: hover)').matches) return;
  show();
};
const leave = event => {
  if (event.pointerType !== 'touch') armClose();
};
const blur = event => {
  const next = event.relatedTarget;
  if (anchor.current?.contains(next) || panel.current?.contains(next)) return;
  cancelClose();
  open = false;
};
$effect(() => {
  if (!open) return;
  const composition = observeComposition(document);
  const close = () => { cancelClose(); open = false; };
  const focusOutside = event => {
    const target = event.target;
    if (!anchor.current?.contains(target) && !panel.current?.contains(target)) close();
  };
  const visibilityChanged = () => { if (document.visibilityState === 'hidden') close(); };
  const dismiss = event => {
    if (composition.guards(event) || isBehindModal(anchor.current) || event.defaultPrevented
      || event.ctrlKey || event.altKey || event.metaKey || event.shiftKey || event.key !== 'Escape') return;
    event.preventDefault();
    event.stopPropagation();
    if (event.repeat) return;
    cancelClose();
    if (panel.current?.contains(document.activeElement)) anchor.current?.focus();
    open = false;
  };
  document.addEventListener('keydown', dismiss, true);
  document.addEventListener('focusin', focusOutside);
  document.addEventListener('visibilitychange', visibilityChanged);
  window.addEventListener('blur', close);
  return () => {
    document.removeEventListener('keydown', dismiss, true);
    document.removeEventListener('focusin', focusOutside);
    document.removeEventListener('visibilitychange', visibilityChanged);
    window.removeEventListener('blur', close);
    composition.dispose();
  };
});
</script>
{#snippet label()}<IconWarningOutlineRegular size={12} />{warning.label}{/snippet}
{#snippet tag()}<Tag tone="warning" className={css.warningTag} children={label} />{/snippet}
<ApprovalWarningTitleId bind:id={titleId} /><Button ref={anchor} size="sm" className={css.warningTrigger} style={{ anchorName }} aria-haspopup="dialog"
  aria-expanded={open} aria-controls={open ? id : undefined} onClick={show}
  onPointerEnter={enter} onPointerLeave={leave}
  onFocus={event => { if (event.currentTarget.matches(':focus-visible')) show(); }} onBlur={blur} children={tag}
/>{#if open}<Portal><MenuSurface ref={panel} {id} role="dialog" aria-labelledby={titleId} tabIndex={-1}
  className={css.warningPopover} style={{ positionAnchor: anchorName }}
  onPointerEnter={enter} onPointerLeave={leave} onFocus={cancelClose} onBlur={blur}
><h3 id={titleId} class={css.warningTitle}>{warning.title}</h3>{#each warning.detail.split('\n\n') as paragraph}<p>{paragraph}</p>{/each}</MenuSurface></Portal>{/if}
