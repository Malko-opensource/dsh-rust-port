<script>
import clsx from "clsx";
import css from "../../ported/packages/client/ui-settings-general/src/client/HostReleasePrompt.module.css";
let { label, from, to, done } = $props();

</script>
<span class={css.label}>{label}</span><span class={clsx(css.release, done ? css.faded : css.solid)}>{from}</span><span aria-hidden={"true"} class={clsx(css.line, done ? css.done : css.pending)}></span><span class={clsx(css.release, done ? css.solid : css.faded)}>{to}</span>
