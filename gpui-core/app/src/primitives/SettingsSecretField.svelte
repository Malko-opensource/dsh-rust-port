<script lang="ts">
import css from "../ported/packages/client/ui-primitives/src/client/settings-form/fields.module.css";
import Tag from './Tag.svelte';
import { controlledEdit } from './control-dom.js';
let { id, label, hint, text, disabled, onEdit, configured, stateLabel } = $props();
</script>
<div class={css.field}><div class={css.head}><label class={css.label} for={id}>{label}</label><span class={css.badges}><Tag tone={configured ? 'neutral' : 'quiet'} children={stateLabel} /></span></div><input {id} class={css.input} type="password" autocomplete="new-password" defaultValue={text} value={text} {disabled} oninput={event => controlledEdit(event, (event) => { onEdit(event.currentTarget.value); }, () => text, "value")} /><p class={css.hint}>{hint}</p></div>
