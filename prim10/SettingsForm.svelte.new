<script module lang="ts">
import type { SettingsFormShell } from '../ported/packages/client/ui-primitives/src/client/settings-form/form-model.ts';
/** The copy the form frame renders, from the owning plugin's dictionary. */
export interface SettingsFormLabels {
  /** Shown in place of the controls while the namespace is not served. */
  unavailable: string
  /** Shown over the controls while the document is read-only. */
  readOnly: string
  /** Shown beside the save after a save the Host did not accept. */
  saveFailed: string
  /** The save control. */
  save: string
  /** The save control while a save is crossing the wire. */
  saving: string
}
/** Form chrome shared by every settings page. */
export interface SettingsFormProps {
  labels: SettingsFormLabels
  state: SettingsFormShell
  onSave: () => void
  /** Drop every staged edit; the form calls it when it leaves the page. */
  onDiscard: () => void
  /** The plugin's controls: snippet or text. */
  children: unknown
}
</script>
<script lang="ts">
import { primaryClick } from './control-dom.js';
import { onDestroy } from 'svelte';
import css from "../ported/packages/client/ui-primitives/src/client/settings-form/SettingsForm.module.css";
import Content from './Content.svelte';
let { labels, state, onSave, onDiscard, children } = $props();
// React keeps the latest onDiscard in a ref and calls it once on unmount.
onDestroy(() => { onDiscard(); });
let blocked = $derived(!state.dirty || state.invalid || state.saving);
</script>
{#if !state.available}<p class={css.unavailable} role="status">{labels.unavailable}</p>{:else}<div class={css.form}>{#if !state.writable}<p class={css.readOnly} role="status">{labels.readOnly}</p>{/if}<Content node={children} /><div class={css.footer}>{#if state.failed}<p class={css.failed} role="status">{labels.saveFailed}</p>{/if}<button type="button" class={css.save} disabled={blocked} onclick={primaryClick(onSave)}>{state.saving ? labels.saving : labels.save}</button></div></div>{/if}
