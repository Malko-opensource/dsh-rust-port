<script module lang="ts">
export interface RiskConfirmationProps {
  open: boolean
  title: string
  description: string
  acknowledgeLabel: string
  cancelLabel: string
  closeLabel: string
  confirmLabel: string
  acknowledged: boolean
  disabled?: boolean
  onAcknowledgedChange: (acknowledged: boolean) => void
  onCancel: () => void
  onConfirm: () => void
}
</script>
<script lang="ts">
import Button from "./Button.svelte";
import Checkbox from "./Checkbox.svelte";
import Modal from "./Modal.svelte";
import css from "../ported/packages/client/ui-primitives/src/client/RiskConfirmation.module.css";
let { open, title, description, acknowledgeLabel, cancelLabel, closeLabel, confirmLabel, acknowledged, disabled = false, onAcknowledgedChange, onCancel, onConfirm } = $props();
</script>
<Modal open={open} onClose={onCancel} title={title} tone="warning" closeLabel={closeLabel} className={css.confirmation ?? ''} contentClassName={css.confirmationContent ?? ''}>{#snippet footer()}<Button variant="outline" className={css.modalAction} onClick={onCancel}>{cancelLabel}</Button><Button variant="primary" className={css.confirmAction} disabled={disabled || !acknowledged} onClick={onConfirm}>{confirmLabel}</Button>{/snippet}<p class={css.description}>{description}</p><Checkbox className={css.acknowledgement} checked={acknowledged} disabled={disabled} modalAutofocus={true} label={acknowledgeLabel} onChange={onAcknowledgedChange}></Checkbox></Modal>
