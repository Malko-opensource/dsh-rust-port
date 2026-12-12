// A controlled native text field as React keeps one: the attachment reports each edit as React's onChange does
// (shared/text-change.js), and once the owner has handled it, a value the owner did not take is written back, so the
// field always shows the value prop.
import { flushSync } from 'svelte';
import { textChange } from '../shared/text-change.js';

/**
 * Attachment of a controlled text field.
 * @param {() => string | number} value - the value prop, read after the owner's update.
 * @param {(event: Event) => void} report - the onChange handler.
 * @returns the attachment.
 */
export function controlled(value, report) {
  return (node) => textChange((event) => {
    report(event);
    flushSync();
    const current = value();
    // A number field compares loosely, as React's does, so "1.0" stays while the value is 1.
    const stale = node.type === 'number' ? (current === 0 && node.value === '') || node.value != current : node.value !== current;
    if (stale) node.value = String(current);
  })(node);
}

/**
 * Attachment mirroring a controlled input's value into its `value` attribute, as React's value-attribute syncing does:
 * a number field the user is typing in (the focused one) keeps its attribute until it loses focus to another update.
 * @param {() => string | number} value - the value prop.
 * @returns the attachment.
 */
export function valueAttribute(value) {
  return (node) => {
    const current = String(value());
    if (node.type === 'number' && node.ownerDocument.activeElement === node && node.hasAttribute('value')) return;
    if (node.getAttribute('value') !== current) node.setAttribute('value', current);
  };
}

/**
 * The `attach` action of a controlled Input primitive. The primitive reports typed edits (input events) only, while
 * React's onChange also reports a `change` event whose value its tracker has not seen (as fireEvent.change sends), so the
 * ports hand the primitive no onChange and report through this action instead.
 * @param {() => string} value - the value prop.
 * @param {(event: Event) => void} report - the onChange handler.
 * @returns {(node: HTMLInputElement) => { destroy(): void }} the action.
 */
export function controlledInput(value, report) {
  return node => ({ destroy: controlled(value, report)(node) });
}
