<script lang="ts">
import clsx from 'clsx';
import css from "../ported/packages/client/ui-primitives/src/client/InlineEditor.module.css";
import { controlAutofocus, controlledEdit } from './control-dom.js';
let { value, label, onChange, onSave, onCancel, className } = $props();
let node = $state(null);
// React useLayoutEffect([value]) runs after the new value is committed; $effect runs after this component's DOM
// update and before paint, so the height fits the new text.
$effect(() => {
  void value;
  const element = node;
  if (element === null) return;
  const fit = () => {
    element.style.height = 'auto';
    // scrollHeight excludes the border that the border-box height includes.
    element.style.height = `${element.scrollHeight + element.offsetHeight - element.clientHeight}px`;
  };
  fit();
  // A width change rewraps the text; the refit height leaves the width unchanged.
  const observer = new ResizeObserver(fit);
  observer.observe(element);
  return () => { observer.disconnect(); };
});
function onkeydown(event) {
  if (event.key === 'Escape') {
    onCancel();
    return;
  }
  // keyCode 229 is the legacy IME-composition signal engines emit without isComposing.
  const composing = event.isComposing || Reflect.get(event, 'keyCode') === 229;
  if (event.key !== 'Enter' || event.shiftKey || composing) return;
  event.preventDefault();
  onSave();
}
</script>
<textarea bind:this={node} use:controlAutofocus={true} rows={1} class={clsx(css.editor, className)} aria-label={label} defaultValue={value} {value} oninput={event => controlledEdit(event, (event) => { onChange(event.currentTarget.value); }, () => value, "value")} {onkeydown}></textarea>
