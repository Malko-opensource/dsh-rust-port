<script module lang="ts">
/** Keyed row content, list semantics, and animation readiness. */
export interface AnimatedRowsProps {
  /** Snippet rendering the keyed rows (each with data-row-key). */
  children: unknown
  className: string
  role?: string
  label?: string
  /** Unique DOM-order keys matching the rendered data-row-key attributes. */
  rowKeys: readonly string[]
  ready: boolean
  /** Changes that replace the view or reveal hidden rows settle immediately. */
  resetKey: string
}
const ROW_FADE_MS = 100;
const ROW_GLIDE_MS = 200;
function sameRows(previous, next) {
  return previous.rowKeys.length === next.rowKeys.length
    && previous.rowKeys.every((key, index) => key === next.rowKeys[index]);
}
function visibleViewport(list) {
  const rect = list.getBoundingClientRect();
  return {
    top: Math.max(0, rect.top), bottom: Math.min(window.innerHeight, rect.bottom),
    left: Math.max(0, rect.left), right: Math.min(window.innerWidth, rect.right),
  };
}
function intersects(row, viewport) {
  return row.bottom > viewport.top && row.top < viewport.bottom
    && row.right > viewport.left && row.left < viewport.right;
}
</script>
<script lang="ts">
import { onDestroy, untrack } from 'svelte';
import css from "../ported/packages/client/ui-primitives/src/client/AnimatedRows.module.css";
import Content from './Content.svelte';
import { ownerCapture, providePortalOwner } from './popup-dom.svelte.js';
/**
 * Animates keyed rows only when their rendered membership or order changes. The React class used
 * getSnapshotBeforeUpdate/componentDidUpdate; here a pre effect snapshots before the DOM update and a post effect
 * animates after it, both keyed on rowKeys, ready and resetKey (the props componentDidUpdate compares).
 */
let { children, className, role, label, rowKeys, ready, resetKey } = $props();
let armed = false;
// React's onPointerDownCapture/onKeyDownCapture on the list also run for presses and keys in portals rendered in
// its rows (a session row's hover card): those portals register here. An enclosing owner's capture handler that
// stops the event (a dialog's onKeyDownCapture) keeps it from arming, as React's capture phase does.
const arm = () => { armed = true; };
const armFromPortal = ownerCapture(arm);
providePortalOwner(node => {
  node.addEventListener('pointerdown', armFromPortal, true);
  node.addEventListener('keydown', armFromPortal, true);
  return () => { node.removeEventListener('pointerdown', armFromPortal, true); node.removeEventListener('keydown', armFromPortal, true); };
});
let list = $state(null);
let overlay = $state(null);
const movements = new Map();
const exits = new Map();
let previous = untrack(() => ({ rowKeys, ready, resetKey }));
let snapshot = null;
let mountedPre = false;
let mountedPost = false;

function readPositions() {
  const rows = list.querySelectorAll('[data-row-key]');
  return new Map(Array.from(rows, element => [element.dataset.rowKey, {
    element,
    rect: element.getBoundingClientRect(),
    opacity: movements.has(element) ? Number(getComputedStyle(element).opacity) : 1,
  }]));
}
function move(element, keyframes, duration) {
  const animation = element.animate(keyframes, { duration, easing: 'ease-out' });
  movements.set(element, animation);
  animation.onfinish = () => { movements.delete(element); animation.cancel(); };
}
function cancelMovements() {
  for (const animation of movements.values()) {
    animation.onfinish = null;
    animation.cancel();
  }
  movements.clear();
}
function removeExit(key) {
  const exit = exits.get(key);
  if (exit === undefined) return;
  exit.animation.onfinish = null;
  exit.animation.cancel();
  exit.element.remove();
  exits.delete(key);
}
function clear() {
  cancelMovements();
  for (const key of exits.keys()) removeExit(key);
}
function snapshotBeforeUpdate(prev, next) {
  if (!armed || sameRows(prev, next) || prev.resetKey !== next.resetKey
    || !prev.ready || !next.ready || list === null
    || typeof list.animate !== 'function'
    || window.matchMedia('(prefers-reduced-motion: reduce)').matches) return null;
  const viewport = visibleViewport(list);
  const positions = readPositions();
  const nextKeys = new Set(next.rowKeys);
  const removed = new Map();
  for (const [key, row] of positions) {
    if (nextKeys.has(key) || !intersects(row.rect, viewport)) continue;
    const clone = row.element.cloneNode(true);
    clone.removeAttribute('data-row-key');
    clone.inert = true;
    clone.style.paddingInlineStart = getComputedStyle(row.element).paddingInlineStart;
    removed.set(key, { ...row, element: clone });
  }
  return { viewport, positions, removed };
}
function didUpdate(prev, next, snap) {
  if (snap === null) {
    if (!sameRows(prev, next) || prev.resetKey !== next.resetKey || prev.ready !== next.ready) clear();
    return;
  }
  cancelMovements();
  const viewport = visibleViewport(list);
  const origin = overlay.getBoundingClientRect();
  const positions = readPositions();
  for (const [key, row] of positions) {
    removeExit(key);
    const previousRow = snap.positions.get(key);
    if (!intersects(row.rect, viewport)
      && (previousRow === undefined || !intersects(previousRow.rect, snap.viewport))) continue;
    if (previousRow === undefined) {
      move(row.element, [{ opacity: 0 }, { opacity: 1 }], ROW_FADE_MS);
      continue;
    }
    const dx = previousRow.rect.left - row.rect.left;
    const dy = previousRow.rect.top - row.rect.top;
    if (dx === 0 && dy === 0 && previousRow.opacity === 1) continue;
    move(row.element, [
      { transform: `translate(${String(dx)}px, ${String(dy)}px)`, opacity: previousRow.opacity },
      { transform: 'translate(0, 0)', opacity: 1 },
    ], ROW_GLIDE_MS);
  }
  for (const [key, row] of snap.removed) {
    const { element } = row;
    removeExit(key);
    Object.assign(element.style, {
      position: 'absolute', margin: '0', transform: 'none', boxSizing: 'border-box',
      left: `${String(row.rect.left - origin.left)}px`,
      top: `${String(row.rect.top - origin.top)}px`,
      width: `${String(row.rect.width)}px`, height: `${String(row.rect.height)}px`,
    });
    overlay.append(element);
    const animation = element.animate([{ opacity: row.opacity }, { opacity: 0 }], {
      duration: ROW_FADE_MS, easing: 'ease-out', fill: 'forwards',
    });
    exits.set(key, { element, animation });
    animation.onfinish = () => { removeExit(key); };
  }
}
$effect.pre(() => {
  const next = { rowKeys, ready, resetKey };
  untrack(() => {
    if (!mountedPre) { mountedPre = true; return; }
    snapshot = snapshotBeforeUpdate(previous, next);
  });
});
$effect(() => {
  const next = { rowKeys, ready, resetKey };
  untrack(() => {
    if (!mountedPost) { mountedPost = true; return; }
    const prev = previous, snap = snapshot;
    previous = next;
    snapshot = null;
    didUpdate(prev, next, snap);
  });
});
onDestroy(clear);
</script>
<div bind:this={list} class={className} {role} aria-label={label} onpointerdowncapture={arm} onkeydowncapture={arm}><Content node={children} /></div><div bind:this={overlay} class={css.exits} aria-hidden="true"></div>
