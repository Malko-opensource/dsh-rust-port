<script>
  import { untrack } from 'svelte';
  import Button from '../primitives/Button.svelte';
  import Modal from '../primitives/Modal.svelte';
  import Toast from '../primitives/Toast.svelte';
  import { IconWarningOutlineRegular } from '../ported/packages/client/ui-primitives/src/client/icons/index.ts';

  let { matched, useAccount, usePlatformPage, platformAvailable, t } = $props();
  const status = $derived(useAccount(account => account.view?.status));
  const failed = $derived(useAccount(account => account.failed));
  const signedIn = $derived(status === 'credential-stored');
  const platformPage = $derived(usePlatformPage?.(page => page));
  const waiting = $derived(status === undefined && !failed && platformAvailable);
  let previouslySignedIn = false;
  let closed = $state(false);

  function close() {
    if (closed) return;
    closed = true;
    matched.dismiss();
  }

  $effect(() => {
    const currentStatus = status;
    if (currentStatus === undefined) return;
    const signedOut = previouslySignedIn && currentStatus === 'signed-out';
    previouslySignedIn = currentStatus === 'credential-stored';
    if (signedOut) untrack(close);
  });
</script>

{#if !waiting && !closed}
  {#if !signedIn || !platformAvailable}
    {#snippet icon()}<IconWarningOutlineRegular size={18} />{/snippet}
    <Toast text={matched.message} {icon} onDone={close} />
  {:else if platformPage === null}
    <Modal open title={t('quotaTitle')} closeLabel={t('close')} description={matched.message} onClose={close}>
      {#snippet footer()}<Button variant="outline" onclick={close}>{t('close')}</Button>{/snippet}
    </Modal>
  {/if}
{/if}
