<script>
import StateDot from "../primitives/StateDot.svelte";
import css from "../ported/packages/client/ui-sidebar-documentpreview/src/client/LoadingIndicator.module.css";
import clsx from "clsx";
let { label, inline = false } = $props();


</script>

<span class={clsx(css.loading, inline && css.inline)} role={"status"} aria-label={label} data-document-loading={true}><StateDot state={"ongoing"} size={inline ? 14 : 28}></StateDot>{#if !inline}<span>{label}</span>{/if}</span>
