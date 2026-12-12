<script module lang="ts">
/** What every settings field control needs regardless of its value type. */
export interface SettingsFieldProps {
  /** Stable id associating the label with its control. */
  id: string
  label: string
  /** One-line explanation rendered under the control. */
  hint: string
  /** Draft text this control renders. */
  text: string
  /** True when saving would leave a user-layer entry for this field. */
  overridden: boolean
  /** True when the draft is not a value this field accepts. */
  invalid: boolean
  overriddenLabel: string
  resetLabel: string
  invalidLabel: string
  /** Disables every control (read-only document, or an unavailable namespace). */
  disabled: boolean
  onEdit: (text: string) => void
  onReset: () => void
}
</script>
<script lang="ts">
import { IconInfoOutlineRegular } from "../ported/packages/client/ui-primitives/src/client/icons/index.ts";
import css from "../ported/packages/client/ui-primitives/src/client/settings-form/fields.module.css";
import Content from './Content.svelte';
import Tag from './Tag.svelte';
import { controlledEdit, primaryClick } from './control-dom.js';
let { id, label, hint, text, overridden, invalid, overriddenLabel, resetLabel, invalidLabel, disabled, onEdit, onReset, help, numeric, placeholder } = $props();
let helpOpen = $state(false);
let helpId = $derived(`${id}-help`);
let messageId = $derived(`${id}-message`);
let hasMessage = $derived(invalid || Boolean(hint));
let description = $derived([hasMessage ? messageId : '', helpOpen ? helpId : ''].filter(Boolean).join(' '));
</script>
<div class={css.field}><div class={css.head}><div class={css.labelGroup}><label class={css.label} for={id}>{label}</label>{#if help !== undefined}<button type="button" class={css.helpButton} aria-label={help.label} aria-expanded={helpOpen} aria-controls={helpId} onclick={primaryClick(() => { helpOpen = !helpOpen; })}><IconInfoOutlineRegular size={12} /></button>{/if}</div>{#if overridden}<span class={css.badges}><Tag tone="neutral" children={overriddenLabel} /><button type="button" class={css.reset} {disabled} onclick={primaryClick(onReset)}>{resetLabel}</button></span>{/if}</div><input {id} class={css.input} type="text" inputmode={numeric === true ? 'numeric' : undefined} aria-invalid={invalid ? true : undefined} aria-describedby={description || undefined} defaultValue={text} value={text} placeholder={placeholder ?? ''} {disabled} oninput={event => controlledEdit(event, (event) => { onEdit(event.currentTarget.value); }, () => text, "value")} />{#if hasMessage}<p id={messageId} class={invalid ? css.invalid : css.hint}>{invalid ? invalidLabel : hint}</p>{/if}{#if help !== undefined && helpOpen}<div id={helpId} class={css.help} role="region" aria-label={help.label}><Content node={help.content} /></div>{/if}</div>
