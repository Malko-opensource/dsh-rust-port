<script>
import clsx from 'clsx';
import css from "../ported/packages/client/ui-primitives/src/client/Switch.module.css";
import { controlAutofocus } from "./control-dom.js";
let { checked, onChange, label, disabled = false, title, className, autoFocus, describedBy } = $props();
</script>
<button type="button" role="switch" aria-checked={checked} aria-label={label} aria-describedby={describedBy} title={title} disabled={disabled} use:controlAutofocus={autoFocus} class={clsx(css.switch, className)} onclick={() => { onChange(!checked); }}><span class={css.thumb}></span></button>
