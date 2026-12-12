<script>
// Port of PermissionSetup (PermissionPanel.tsx): activation guidance when system permissions need attention;
// navigates only to the existing bundle details or dismisses.
import Button from '../../primitives/Button.svelte';
import Modal from '../../primitives/Modal.svelte';
import { systemReady } from './system-ready.js';
let { t, refresh, useCuaPermissions, onDismiss, onOpenDetails } = $props();
const state = $derived(useCuaPermissions(value => value.system));
$effect(() => { refresh(); });
const ready = $derived(state.value !== null && state.error === null && systemReady(state.value));
$effect(() => { if (ready && !state.busy) onDismiss(); });
const body = $derived(t(state.error !== null ? 'setupQueryFailed' : state.value?.platform !== 'windows' ? 'setupBody'
  : state.value.sessionLocked === null ? 'windowsSessionUnknown'
    : state.value.sessionLocked ? 'windowsSetupBody' : 'windowsCaptureUnavailable'));
</script>
{#snippet footer()}<Button variant="ghost" onClick={onDismiss}>{t('later')}</Button><Button variant="primary" data-modal-autofocus="true" onClick={onOpenDetails}>{t('openSetup')}</Button>{/snippet}
{#snippet children()}<p>{body}</p>{/snippet}
<Modal open={!ready && (state.value !== null || (!state.busy && state.error !== null))} title={t(state.value?.platform === 'windows' ? 'windowsSetupTitle' : 'setupTitle')} closeLabel={t('close')} onClose={onDismiss} {footer} {children} />
