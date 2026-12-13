<script>
import FontFamilyRow from "./FontFamilyRow.svelte";
import FontSizeRow from "./FontSizeRow.svelte";
import css from "../ported/packages/client/ui-theme/src/client/FontSettingsGroup.module.css";

let { setFontFamily, setFontSize, ...shared } = $props();
let open = $state.raw(false);
function setOpen(next) { open = typeof next==="function" ? next(open) : next; }
const regionId = $props.id();
</script>
{#snippet family(role)}<FontFamilyRow {...shared} role={role} setFontFamily={(value) => { setFontFamily(role, value); }}></FontFamilyRow>{/snippet}
{#snippet size(role, expander)}<FontSizeRow {...shared} role={role} expander={expander} setFontSize={(px) => { setFontSize(role, px); }}></FontSizeRow>{/snippet}
<div class={css.group}>{@render size('text', { open, controls: regionId, onToggle: () => { setOpen(value => !value); } })}{#if open}<div id={regionId}>{@render family('text')}{@render family('code')}{@render size('code')}{@render family('terminal')}{@render size('terminal')}</div>{/if}</div>
