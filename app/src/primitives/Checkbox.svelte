<script>
import clsx from 'clsx';
import { IconCheckOutlineRegular } from "../ported/packages/client/ui-primitives/src/client/icons/index.ts";
import css from "../ported/packages/client/ui-primitives/src/client/Checkbox.module.css";
import { controlledEdit, initialCheckboxDefault } from "./control-dom.js";
let { checked, onChange, label, disabled = false, title, className, modalAutofocus = false } = $props();
</script>
<label class={clsx(css.checkbox, className)} title={title}><span class={css.control}><input type="checkbox" use:initialCheckboxDefault={checked} checked={checked} disabled={disabled} data-modal-autofocus={modalAutofocus || undefined} onchange={event => controlledEdit(event, (event) => { onChange(event.target.checked); }, () => checked, "checked")} /><span class={css.mark} aria-hidden="true"><IconCheckOutlineRegular size={12}></IconCheckOutlineRegular></span></span><span>{label}</span></label>
