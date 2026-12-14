<!--
  Floating controls shared by every zoomable document renderer (ui-primitives ZoomControls.tsx).
  Props as React: zoom, fit ({label, selected, onSelect}; omitted: no fitting row), className, labels
  (DocumentZoomLabels), visible, onZoom(zoom), onActiveChange(active).
  React's forwardRef handle {showZoom(zoom)}: pass ref ({current} object or callback, as useImperativeHandle fills it),
  or bind:this and call instance.showZoom(zoom). showZoom displays a transient scale until `zoom` changes.
-->
<script module>
import { DOCUMENT_ZOOM } from './document-zoom.ts';
function steppedZoom(zoom, direction) {
  const step = direction === -1 ? Math.ceil(zoom / DOCUMENT_ZOOM.step) - 1 : Math.floor(zoom / DOCUMENT_ZOOM.step) + 1;
  return Math.min(DOCUMENT_ZOOM.maximum, Math.max(DOCUMENT_ZOOM.minimum, step * DOCUMENT_ZOOM.step));
}
</script>
<script>
import clsx from 'clsx';
import { untrack } from 'svelte';
import Button from './Button.svelte';
import Menu from './Menu.svelte';
import Tooltip from './Tooltip.svelte';
import { logicalPointerArea, providePortalOwner } from './popup-dom.svelte.js';
import { IconChevronDownOutlineRegular, IconPlusOutlineRegular } from '../ported/packages/client/ui-primitives/src/client/icons/index.ts';
import css from '../ported/packages/client/ui-primitives/src/client/ZoomControls.module.css';

let { zoom, fit, className, labels, visible, onZoom, onActiveChange, ref } = $props();
let open = $state(false), hovered = $state(false), focused = $state(false);
// React clears the transient scale when the committed zoom changes; showZoom overrides the derived value until then.
let transient = $derived.by(() => { void zoom; return undefined; });
const displayZoom = $derived(transient ?? zoom);
export function showZoom(value) { transient = value; }
// useImperativeHandle(ref, () => ({showZoom}), []) runs in the layout phase, once the toolbar is in the document, and
// again whenever the ref changes: the previous ref is released (callback cleanup or null; object current = null) and
// the new one gets a fresh handle. A callback ref gets the handle (and its cleanup or null after), an object ref holds
// it while mounted. Declared before the activity effect, so the handle is installed before the first report.
$effect(() => {
  const target = ref;
  if (target == null) return;
  const handle = { showZoom };
  if (typeof target === 'function') {
    const cleanup = untrack(() => target(handle));
    return () => { if (typeof cleanup === 'function') cleanup(); else target(null); };
  }
  target.current = handle;
  return () => { target.current = null; };
});
// React's effect lists the three flags and the callback as dependencies: it reports again whenever one of them
// changed since the last report (focus while hovered reports active again), and not when they changed and changed
// back within one batch (keyboard focus moving from one portaled menu row to the next: focusout, then focusin).
// Read each one before combining them, so every flag is a dependency.
let reported = null;
$effect(() => {
  const menuOpen = open, pointerInside = hovered, focusInside = focused, report = onActiveChange;
  const dependencies = [menuOpen, pointerInside, focusInside, report];
  if (reported !== null && dependencies.every((value, index) => Object.is(value, reported[index]))) return;
  reported = dependencies;
  untrack(() => report(menuOpen || pointerInside || focusInside));
});
// The toolbar's React handlers follow the component tree: its portaled menu and tooltips are inside it. Moving from
// the toolbar into the open menu is no pointer leave, and focus moving into the menu is focus inside (onFocusCapture
// on the toolbar runs for it); onBlurCapture checks the DOM toolbar, as React's currentTarget.contains does.
const area = logicalPointerArea(event => { if (event.pointerType !== 'touch') hovered = true; }, () => { hovered = false; });
let toolbar = $state(null);
const focusIn = () => { focused = true; };
const focusOut = event => { if (!toolbar?.contains(event.relatedTarget)) focused = false; };
providePortalOwner(node => {
  const release = area.member(node);
  node.addEventListener('focusin', focusIn, true);
  node.addEventListener('focusout', focusOut, true);
  return () => { release(); node.removeEventListener('focusin', focusIn, true); node.removeEventListener('focusout', focusOut, true); };
});
const items = $derived([
  ...(fit === undefined ? [] : [{ id: 'fit', label: fit.label }, { type: 'separator', id: 'fit-scale' }]),
  ...DOCUMENT_ZOOM.presets.map(value => ({ id: String(value), label: labels.value(value * 100) })),
]);
const selectedId = $derived(fit?.selected === true ? 'fit'
  : DOCUMENT_ZOOM.presets.some(value => value === displayZoom) ? String(displayZoom) : undefined);
const keepFocus = event => { event.preventDefault(); };
</script>
<div class={clsx(css.panel, visible && css.visible, className)} role="toolbar" aria-label={labels.controls}
  data-document-zoom-controls="true" data-document-zoom-visible={visible ? 'true' : undefined}
  bind:this={toolbar} {@attach area.member} onfocusincapture={focusIn} onfocusoutcapture={focusOut}
><Tooltip label={labels.out} side="top">{#snippet children(attach, anchorEvents)}<span class={css.controlAnchor} use:attach {...anchorEvents({})}><Button size="sm" className={css.zoomButton} aria-label={labels.out} disabled={displayZoom <= DOCUMENT_ZOOM.minimum} onMouseDown={keepFocus} onClick={() => { onZoom(steppedZoom(displayZoom, -1)); }}><svg width="14" height="14" viewBox="0 0 16 16" aria-hidden="true"><path d="M2 8h12" fill="none" stroke="currentColor" stroke-width="1.5"></path></svg></Button></span>{/snippet}</Tooltip><Menu open={open} side="top" align="start" portal={true} compact={true} listClassName={css.zoomMenu} items={items} selectedId={selectedId}
  onClose={() => { open = false; }}
  onSelect={selected => { open = false; if (selected === 'fit') fit?.onSelect(); else onZoom(Number(selected)); }}
>{#snippet anchor()}<Button size="sm" className={css.percent} aria-label={labels.menu} aria-expanded={open} onMouseDown={keepFocus} onClick={() => { open = !open; }}><span>{labels.value(Math.round(displayZoom * 100))}</span><IconChevronDownOutlineRegular size={12} /></Button>{/snippet}</Menu><Tooltip label={labels.into} side="top">{#snippet children(attach, anchorEvents)}<span class={css.controlAnchor} use:attach {...anchorEvents({})}><Button size="sm" className={css.zoomButton} aria-label={labels.into} disabled={displayZoom >= DOCUMENT_ZOOM.maximum} onMouseDown={keepFocus} onClick={() => { onZoom(steppedZoom(displayZoom, 1)); }}><IconPlusOutlineRegular size={14} /></Button></span>{/snippet}</Tooltip></div>
