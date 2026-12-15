<!-- `conversation.approval.detail` probe entry: the ui-approval spec's detail renderers (`<code>pnpm test</code>`, or an
     owned `<input aria-label="Approval input">`), with the owner's callId shown for the record. -->
<script>
  let { kind, callId } = $props();
</script>
{#if kind === 'input'}<input aria-label="Approval input" data-call-id={callId} />{:else}<code data-call-id={callId}>pnpm test</code>{/if}
