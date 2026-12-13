<script>
// Port of ShareCreateForm (ShareCreateForm.tsx): the create form's permission fields and expiry row.
import SharePermissionFields from './SharePermissionFields.svelte';
import css from '../../ported/packages/experimental/liveshare/src/client/ShareDialog.module.css';
let { form, disabled = false, t } = $props();
const unavailable = $derived(disabled || form.busy);
</script>
<div class={css.permissions}><SharePermissionFields sessionMode={form.sessionMode} allowsFork={form.allowsFork} offered={form.offered} pluginAccess={form.pluginAccess} capabilities={form.capabilities} disabled={unavailable} sessionModeControlId={form.sessionModeControlId} capabilityControlId={form.capabilityControlId} onSessionMode={(mode) => { form.setSessionMode(mode); }} onAllowsFork={(value) => { form.setAllowsFork(value); }} onPluginAccess={(next) => { form.setPluginAccess(next); }} onCapabilities={(next) => { form.setCapabilities(next); }} {t} /><div class={css.row}><span class={css.rowLabel}>{t('dialog.expiry')}</span><span class={css.description}>{t('dialog.expiry.never')}</span></div></div>
