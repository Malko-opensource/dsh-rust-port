<script>
import clsx from 'clsx';
import { IconCheckOutlineRegular } from "../ported/packages/client/ui-primitives/src/client/icons/index.ts";
import css from "../ported/packages/client/ui-primitives/src/client/Checkbox.module.css";
import { afterClickHandlers, checkedTracker, controlledEdit, initialCheckboxDefault } from "./control-dom.js";
let { checked, onChange, label, disabled = false, title, className, modalAutofocus = false } = $props();
// React reports the change on click (see checkedTracker), so an ancestor's preventDefault() does not hide it.
let tracker;
function track(input) { tracker = checkedTracker(input); return () => { tracker.release(); tracker = undefined; }; }
function onclick(event) {
  if (!tracker?.changed()) return;
  const input = event.currentTarget;
  afterClickHandlers(event, () => controlledEdit({ currentTarget: input }, () => { onChange(input.checked); }, () => checked, "checked"));
}
</script>
<label class={clsx(css.checkbox, className)} title={title}><span class={css.control}><input type="checkbox" use:initialCheckboxDefault={checked} checked={checked} disabled={disabled} data-modal-autofocus={modalAutofocus || undefined} {@attach track} {onclick} /><span class={css.mark} aria-hidden="true"><IconCheckOutlineRegular size={12}></IconCheckOutlineRegular></span></span><span>{label}</span></label>
