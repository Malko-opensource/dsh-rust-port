<script module>
// The mounted Input controls by element, for React's radio-group restore.
const controls = new WeakMap();
</script>
<script>
import clsx from 'clsx';
import css from "../ported/packages/client/ui-primitives/src/client/Input.module.css";
import { flushSync, untrack } from 'svelte';
import { afterClickHandlers, checkedTracker, controlAction, controlRef, nativeControlProps, reactChangeEvent, secondaryClick, valueTracker } from "./control-dom.js";
let { icon, className, ref, attach, element = $bindable(), onChange, onInput, ...rest } = $props();
// React onChange semantics. On a text-like input it fires on every edit (native input), with a React-shaped event
// whose type is 'change', and on a change event whose value React's value tracker has not seen (valueTracker: the last
// value reported or written through the element, as with testing-library's fireEvent.change or some autofill), so an
// edit and the change on blur report once. Known difference: an input event whose value the tracker has seen still
// reports (React skips it), as ported consumers write the value through the element before dispatching input.
// After the owner's handler, a controlled value it did not take is written back (number
// inputs compare loosely, so "1.0" stays while the value is 1) and the value attribute mirrors the control, as
// React's value-attribute syncing does. A checkbox/radio reports on click (React's ChangeEventPlugin), so a click
// whose default an onClick handler prevents still reports the toggled state; a controlled one then returns to
// `checked`. A file input keeps the native change event.
// Svelte-named listeners from already ported consumers (oninput, onchange, onclick) keep the native event and run first.
const kind = $derived(String(rest.type ?? 'text').toLowerCase());
const checkable = $derived(kind === 'checkbox' || kind === 'radio');
const textLike = $derived(!checkable && kind !== 'file');
const native = $derived(nativeControlProps(rest));
function oninput(event) {
  rest.oninput?.(event);
  onInput?.(event);
  if (textLike) reportValue(event, true);
}
let valueChanged = () => true;
function reportValue(event, edit) {
  const input = event.currentTarget;
  if (!valueChanged() && !edit) return;
  // As React's restoreStateIfNeeded, the controlled value returns even when the handler throws.
  try { onChange?.(reactChangeEvent(event)); } finally { restoreValue(input); }
}
function restoreValue(input) {
  if (rest.value === undefined) return;
  flushSync();
  const value = rest.value;
  const kept = kind === 'number' ? !((value === 0 && input.value === '') || input.value != value) : input.value === String(value ?? '');
  if (!kept) input.value = String(value ?? '');
  if (input.getAttribute('value') !== input.value) input.setAttribute('value', input.value);
}
function onchange(event) {
  rest.onchange?.(event);
  if (kind === 'file') onChange?.(reactChangeEvent(event));
  else if (textLike) reportValue(event, false);
}
let checkedChanged = () => false;
function onclick(event) {
  // React detects the toggle (its value tracker) before any onClick runs, then delivers click before change.
  const toggled = checkable && checkedChanged();
  // A secondary-button click runs no onClick in React, but its change detection and restore still run.
  if (!secondaryClick(event)) native.onclick?.(event);
  if (!toggled) return;
  const input = event.currentTarget;
  const change = reactChangeEvent(event);
  afterClickHandlers(event, () => {
    try { onChange?.(change); } finally {
      flushSync();
      restoreChecked(input);
    }
  });
}
// React's restoreControlledState, from the props: the clicked control returns to its checked prop and name, and for a
// radio with a name prop (an empty one included) so does every Input radio of that name in the same form; then each
// one's tracker takes its current state. Known difference: a same-name peer that is not an Input is skipped (React
// restores React-rendered plain inputs and throws for unmanaged ones); no pinned product caller renders a radio Input.
function restoreChecked(input) {
  controls.get(input)?.restore();
  const name = rest.name;
  if (rest.type !== 'radio' || name == null) return;
  let root = input;
  while (root.parentNode) root = root.parentNode;
  const group = [...root.querySelectorAll('input[name="' + String(name).replace(/\n|"|\\/g, ch => '\\' + ch.charCodeAt(0).toString(16) + ' ') + '"][type="radio"]')]
    .filter(node => node.form === input.form);
  for (const node of group) if (node !== input) controls.get(node)?.restore();
  for (const node of group) controls.get(node)?.sync();
}
function trackChecked(input) {
  // React's initInput sets live and default checkedness from the first checked ?? defaultChecked before it tracks the
  // control: a form reset keeps it, and a later uncontrolled defaultChecked changes only the reset default.
  const initial = untrack(() => rest.checked ?? rest.defaultChecked);
  const value = typeof initial !== 'function' && typeof initial !== 'symbol' && Boolean(initial);
  input.checked = value;
  input.defaultChecked = value;
  const tracker = checkedTracker(input);
  checkedChanged = tracker.changed;
  controls.set(input, {
    restore() {
      // React's updateInput writes the name prop back (or removes the attribute) and a controlled checked state.
      const name = rest.name;
      if (name != null && typeof name !== 'function' && typeof name !== 'symbol' && typeof name !== 'boolean') { if (input.name !== String(name)) input.name = String(name); }
      else if (input.hasAttribute('name')) input.removeAttribute('name');
      if (rest.checked != null) input.checked = Boolean(rest.checked);
    },
    sync() { tracker.changed(); },
  });
  const values = valueTracker(input);
  valueChanged = values.changed;
  return () => { controls.delete(input); tracker.release(); checkedChanged = () => false; values.release(); valueChanged = () => true; };
}
</script>
{#snippet controlContent(node)}{#if typeof node === "function"}{@render node()}{:else if Array.isArray(node)}{#each node as part}{@render controlContent(part)}{/each}{:else if typeof node === "string" || typeof node === "number" || typeof node === "bigint"}{node}{/if}{/snippet}
<span class={clsx(css.wrap, className)}>{#if icon != null}<span class={css.icon}>{@render controlContent(icon)}</span>{/if}<input {@attach controlRef(ref)} bind:this={element} {@attach controlAction(attach)} {@attach trackChecked} class={css.input} {...nativeControlProps(rest)} defaultValue={rest.value === undefined ? rest.defaultValue : rest.value} {oninput} {onchange} {onclick} /></span>
