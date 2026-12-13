<!-- Port of packages/client/ui-approval/src/client/ApprovalPanel.tsx: the composer adapter for one pending tool-approval
     waterfall. Renders the shared `conversation.approval.card` factory with the tool approval's one-shot decision policy
     (allow once / reject). The card owns its CSS (ApprovalPanel.module.css); this adapter renders no element of its own. -->
<script>
import FactoryOutlet from '../FactoryOutlet.svelte';
let props = $props();
const request = $derived.by(() => {
  // Every prop is read up front, as the React component re-renders on any of them (the `t` seat changes with the UI
  // language, which also changes what resolveReason returns).
  const { matched: approval, t, resolveReason, renderFactorySlot } = props;
  const reason = approval.displayReason === undefined ? approval.reason : resolveReason(approval.displayReason);
  return renderFactorySlot('conversation.approval.card', {
    requestKey: approval.key,
    title: reason ?? t('escalation', { toolName: approval.toolName }),
    ...(approval.callId === undefined ? {} : { callId: approval.callId }),
    canAnswer: () => approval.answerable,
    onAllow: () => approval.answer('allowed-once'),
    onReject: () => approval.answer('rejected'),
  });
});
</script>
<FactoryOutlet {request} />
