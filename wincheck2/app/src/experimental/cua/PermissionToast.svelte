<script>
// Port of PermissionToast (PermissionPanel.tsx): the shared operation outcome as the global toast, restarted per id.
import Toast from '../../primitives/Toast.svelte';
let props = $props();
const toast = $derived(props.useCuaPermissions(value => value.toast));
</script>
{#if toast}{#key toast.id}<Toast text={toast.kind === 'failed' ? props.t('failed', { message: toast.message }) : props.t(toast.kind)} tone={toast.kind === 'revoked' ? 'success' : undefined} onDone={props.dismissToast} />{/key}{/if}
