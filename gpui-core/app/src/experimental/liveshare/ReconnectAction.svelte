<script>
// Port of ReconnectAction (ManageSharesDialog.tsx): an offline share's manual reconnect while it has not expired.
import Button from '../../primitives/Button.svelte';
import css from '../../ported/packages/experimental/liveshare/src/client/ShareDialog.module.css';
let { share, shares, refreshRow, t } = $props();
let busy = $state(false);
let pending = false;
let error = $state();
const deadline = $derived(share.expiresAt === undefined ? Infinity : Date.parse(share.expiresAt));
let now = $state(Date.now());
$effect(() => {
  if (!Number.isFinite(deadline) || deadline <= now) return;
  const timer = setTimeout(() => { now = Date.now(); }, Math.min(0x7fffffff, Math.max(0, deadline - Date.now())));
  return () => { clearTimeout(timer); };
});
const reconnect = async () => {
  if (pending) return;
  if (Date.now() >= deadline) { now = Date.now(); return; }
  pending = true;
  busy = true;
  error = undefined;
  const shareId = share.shareId;
  try {
    const result = await shares.reconnect({ shareId });
    if (!result.ok) {
      switch (result.error.code) {
        case 'liveshareShares/share-not-found': error = 'viewer.reason.share-not-found'; break;
        case 'liveshareShares/share-expired': error = 'viewer.reason.share-expired'; break;
        case 'liveshareShares/owner-state-held': error = 'dialog.ownerStateHeld'; break;
        default: error = 'manage.reconnectFailed';
      }
    }
  } catch {
    error = 'manage.reconnectFailed';
  } finally {
    await refreshRow(shareId);
    pending = false;
    busy = false;
  }
};
</script>
{#if now < deadline}{#if error !== 'viewer.reason.share-not-found' && error !== 'viewer.reason.share-expired'}<Button variant="outline" size="sm" disabled={busy} onclick={() => { void reconnect(); }}>{t(busy ? 'manage.reconnecting' : 'manage.reconnect')}</Button>{/if}{#if error !== undefined}<span class={css.error} role="alert">{t(error)}</span>{/if}{/if}
