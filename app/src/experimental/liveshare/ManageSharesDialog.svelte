<script>
// Port of LiveshareManageSharesDialog (ManageSharesDialog.tsx): every share this owner holds, with open,
// reconnect and a confirmed stop.
import { untrack } from 'svelte';
import Button from '../../primitives/Button.svelte';
import Modal from '../../primitives/Modal.svelte';
import RiskConfirmation from '../../primitives/RiskConfirmation.svelte';
import ReconnectAction from './ReconnectAction.svelte';
import css from '../../ported/packages/experimental/liveshare/src/client/ShareDialog.module.css';
let { shares, onOpenShare, onClose, t } = $props();
let shareList = $state.raw([]);
let loaded = $state(false);
let error = $state('');
let stopTarget = $state.raw();
let stopAcknowledged = $state(false);
let stopping = $state(false);

$effect(() => {
  const source = shares, translate = t;
  let cancelled = false;
  untrack(() => {
    void source.list()
      .then((listed) => {
        if (cancelled) return;
        if (!listed.ok) throw new Error('shares unavailable');
        shareList = listed.value.shares;
        loaded = true;
      })
      .catch(() => {
        if (!cancelled) error = translate('manage.unavailable');
      });
  });
  return () => { cancelled = true; };
});

const refreshRow = async (shareId) => {
  try {
    const listed = await shares.list();
    if (!listed.ok) { error = t('manage.unavailable'); return; }
    const row = listed.value.shares.find(share => share.shareId === shareId);
    shareList = shareList.flatMap(share => share.shareId === shareId ? row ?? [] : share);
    error = '';
  } catch {
    error = t('manage.unavailable');
  }
};

const stopShare = async () => {
  const target = stopTarget;
  if (target === undefined) return;
  stopping = true;
  error = '';
  try {
    const stopped = await shares.stop({ shareId: target.shareId });
    if (!stopped.ok) {
      error = stopped.error.code === 'liveshareShares/owner-state-held'
        ? t('dialog.ownerStateHeld')
        : t('dialog.stopFailed');
      return;
    }
    shareList = shareList.filter(share => share.shareId !== target.shareId);
    stopTarget = undefined;
    stopAcknowledged = false;
  } catch {
    error = t('dialog.stopFailed');
  } finally {
    stopping = false;
  }
};
const openOf = (share) => {
  const primary = share.sessionIds?.[0] ?? share.sessionId ?? '';
  return primary === '' || onOpenShare === undefined ? undefined : () => { onOpenShare(primary, share.sessionTitle); };
};
</script>
{#snippet footer()}<Button variant="primary" onclick={onClose}>{t('manage.done')}</Button>{/snippet}
<Modal open {onClose} title={t('manage.title')} closeLabel={t('manage.done')} className={css.modal} {footer}><div class={css.form}><p class={css.description}>{t('manage.description')}</p>{#if !loaded && error === ''}<p class={css.noRequests}>{t('manage.loading')}</p>{/if}{#if loaded && shareList.length === 0}<p class={css.noRequests}>{t('manage.empty')}</p>{/if}{#if shareList.length !== 0}<ul class={css.outgoingList}>{#each shareList as share (share.shareId)}{@const open = openOf(share)}<li class={css.outgoingItem}><div class={css.managerRow}><strong title={share.sessionTitle}>{share.sessionTitle}</strong><span class={share.online ? css.online : css.offline}>{t(share.online ? 'dialog.share.online' : share.reconnectStopped === true ? 'manage.reconnectStopped' : 'dialog.share.offline')}</span><div class={css.managerActions}>{#if !share.online}<ReconnectAction {share} {shares} {refreshRow} {t} />{/if}<Button variant="outline" size="sm" disabled={open === undefined} onclick={open}>{t('manage.open')}</Button><Button variant="ghost" size="sm" onclick={() => { stopTarget = share; stopAcknowledged = false; }}>{t('manage.cancelShare')}</Button></div></div></li>{/each}</ul>{/if}{#if error !== ''}<div class={css.error} role="alert">{error}</div>{/if}</div><RiskConfirmation open={stopTarget !== undefined} title={t('manage.stop.title')} description={t('manage.stop.description')} acknowledgeLabel={t('manage.stop.acknowledge')} cancelLabel={t('dialog.cancel')} closeLabel={t('manage.done')} confirmLabel={t('dialog.stop')} acknowledged={stopAcknowledged} disabled={stopping} onAcknowledgedChange={(value) => { stopAcknowledged = value; }} onCancel={() => { stopAcknowledged = false; stopTarget = undefined; }} onConfirm={() => { void stopShare(); }} /></Modal>
