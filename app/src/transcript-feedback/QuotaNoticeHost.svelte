<script>
  import ForwardSlot from '../ForwardSlot.svelte';
  import Toast from '../primitives/Toast.svelte';
  import { IconWarningOutlineRegular } from '../ported/packages/client/ui-primitives/src/client/icons/index.ts';

  let { useNotice, dismissNotice, keepNoticeOpen, renderSlotChain, t } = $props();
  const notice = $derived(useNotice(current => current));
</script>

{#if notice !== null}
  {#key notice.seq}
    {@const message = t('message.failure.quota')}
    <ForwardSlot request={renderSlotChain('shell.quota-notice', {
      code: notice.code, message, dismiss: dismissNotice, keepOpen: keepNoticeOpen,
    })}>
      {#snippet fallback()}
        {#snippet icon()}<IconWarningOutlineRegular size={18} />{/snippet}
        <Toast text={message} {icon} onDone={dismissNotice} />
      {/snippet}
    </ForwardSlot>
  {/key}
{/if}
