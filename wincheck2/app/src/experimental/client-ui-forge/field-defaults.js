// React DOM keeps a field's defaults with its control: a controlled text field's default follows its value (the value
// attribute, or a textarea's text), and a checkbox or radio's default checkedness is the checked state it was created
// with (initInput). A native form reset restores those defaults, so the ports set them the same way.
import { untrack } from 'svelte';

/**
 * Attachment that gives a checkbox or radio the default checkedness of its first checked state, once.
 * @param {() => boolean} checked - the control's checked state.
 */
export function initialChecked(checked) {
  return (node) => { node.defaultChecked = untrack(checked); };
}
