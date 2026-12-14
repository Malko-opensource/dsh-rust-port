<script>
// Port of ApplicationApproval (packages/experimental/cua/src/client/ApplicationApproval.tsx): the shared approval
// card over the existing pending-question answer channel; no new request or answer lifetime.
//
// HOST REGISTRATION NEEDED: the card itself is not owned by cua. In the original it is the factory definition
// registered by packages/client/ui-approval/src/client/index.ts:
//   ctx.slots.registerFactory({ name: 'conversation.approval.card', scope: 'session', locale: NS,
//     children: { 'conversation.approval.detail': { kind: 'single', scope: 'session' } } }, ApprovalCard)
// with ApprovalCard exported from packages/client/ui-approval/src/client/ApprovalCard.tsx. The Svelte card is ported in
// app/src/approval/ (ApprovalCard.svelte) and registered by the ui-approval plugin port app/src/approval/plugin.js
// (registerApprovalCard / registerApprovalLocale in app/src/approval/index.js). Like the original, cua does not
// register it: until that plugin is loaded, FactoryOutlet below renders nothing.
import FactoryOutlet from '../../FactoryOutlet.svelte';
let { matched, resolveText, renderFactorySlot, t } = $props();
const request = $derived.by(() => {
  const { pending, item, intent } = matched;
  const always = intent.always;
  const answer = label => pending.answer({ answers: [{ id: item.id, selected: [label] }] });
  return renderFactorySlot('conversation.approval.card', {
    requestKey: pending.key,
    ...(item.id === 'cua-app-access' ? { warning: { label: t('approvalRisks'), title: t('approvalRiskTitle'), detail: t('approvalRiskNotice') } } : {}),
    title: intent.display === undefined ? item.question : resolveText(intent.display.question),
    ...(item.detail === undefined ? {} : {
      description: intent.display?.detail === undefined ? item.detail : resolveText(intent.display.detail),
    }),
    ...(intent.subject === undefined ? {} : { subject: intent.subject }),
    allowLabel: intent.display?.approve === undefined ? intent.approve : resolveText(intent.display.approve),
    canAnswer: () => pending.snapshot().channel !== 'none' && !pending.snapshot().closed,
    onAllow: () => answer(intent.approve),
    onReject: () => answer(intent.reject),
    ...(always === undefined ? {} : { onAlways: () => answer(always) }),
  });
});
</script>
<FactoryOutlet {request} />
