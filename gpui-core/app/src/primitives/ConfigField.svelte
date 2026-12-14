<script module lang="ts">
/** Field state and localized controls supplied by the owning form. */
export interface ConfigFieldProps {
  label: string
  /** Editable text; containers may use JSON. */
  value: string
  /** Hide the input text and disable browser password autofill. */
  secret: boolean
  /** Finite choices; an empty list uses a text control. */
  choices: readonly string[]
  disabled: boolean
  overridden: boolean
  invalid: boolean
  labels: { reset: string; inherited: string; invalid: string }
  onChange: (value: string) => void
  onReset: () => void
}
</script>
<script lang="ts">
import css from "../ported/packages/client/ui-primitives/src/client/ConfigField.module.css";
import { controlledEdit, primaryClick } from './control-dom.js';
let { label, value, secret, choices, disabled, overridden, invalid, labels, onChange, onReset } = $props();
// React useId; the id only pairs the label with its control.
const id = $props.id();
</script>
<div class={css.field}><div class={css.head}><label for={id}>{label}</label>{#if overridden}<button type="button" {disabled} onclick={primaryClick(onReset)}>{labels.reset}</button>{/if}</div>{#if choices.length > 0}<select {id} {value} {disabled} aria-invalid={invalid} onchange={event => controlledEdit(event, (event) => { if (event.target.value === '') onReset(); else onChange(event.target.value); }, () => value, "value")}><option value="" selected={value === ''}>{labels.inherited}</option>{#each choices as choice (choice)}<option value={choice} selected={value === choice}>{choice}</option>{/each}</select>{:else if secret}<input {id} type="password" autocomplete="new-password" defaultValue={value} {value} {disabled} aria-invalid={invalid} oninput={event => controlledEdit(event, (event) => { onChange(event.currentTarget.value); }, () => value, "value")} />{:else}<textarea {id} defaultValue={value} {value} {disabled} aria-invalid={invalid} rows={Math.min(8, Math.max(1, value.split('\n').length))} oninput={event => controlledEdit(event, (event) => { onChange(event.currentTarget.value); }, () => value, "value")}></textarea>{/if}{#if invalid}<p role="status">{labels.invalid}</p>{/if}</div>
