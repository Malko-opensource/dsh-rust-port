use ported_runtime::{brands::*,wire::WireText};
pub fn inspect() -> usize {
let mut count = 0;
for raw in [&[][..], &[0u16, 65, 0xd800, 0xffff][..]] { assert_eq!(port_brand_1514b74e0f86::f_AttachmentId(WireText(raw.to_vec())).into_inner().0, raw); }
count += 1;
for raw in [&[][..], &[0u16, 65, 0xd800, 0xffff][..]] { assert_eq!(port_brand_1514b74e0f86::f_ImageVariantId(WireText(raw.to_vec())).into_inner().0, raw); }
count += 1;
for raw in [&[][..], &[0u16, 65, 0xd800, 0xffff][..]] { assert_eq!(port_brand_994592bf9b4d::f_BrowserUseProviderName(WireText(raw.to_vec())).into_inner().0, raw); }
count += 1;
for raw in [&[][..], &[0u16, 65, 0xd800, 0xffff][..]] { assert_eq!(port_brand_22ceedc17211::f_CompactionId(WireText(raw.to_vec())).into_inner().0, raw); }
count += 1;
for raw in [&[][..], &[0u16, 65, 0xd800, 0xffff][..]] { assert_eq!(port_brand_5def58a02797::f_ComputerUseProviderName(WireText(raw.to_vec())).into_inner().0, raw); }
count += 1;
for raw in [&[][..], &[0u16, 65, 0xd800, 0xffff][..]] { assert_eq!(port_types_22a48cfd3f08::f_SessionId(WireText(raw.to_vec())).into_inner().0, raw); }
count += 1;
for raw in [&[][..], &[0u16, 65, 0xd800, 0xffff][..]] { assert_eq!(port_identity_94178a67e275::f_OfficeSourceKey(WireText(raw.to_vec())).into_inner().0, raw); }
count += 1;
for raw in [&[][..], &[0u16, 65, 0xd800, 0xffff][..]] { assert_eq!(port_identity_94178a67e275::f_OfficeKitGeneration(WireText(raw.to_vec())).into_inner().0, raw); }
count += 1;
for raw in [&[][..], &[0u16, 65, 0xd800, 0xffff][..]] { assert_eq!(port_identity_94178a67e275::f_OfficeKitKey(WireText(raw.to_vec())).into_inner().0, raw); }
count += 1;
for raw in [&[][..], &[0u16, 65, 0xd800, 0xffff][..]] { assert_eq!(port_api_56c75594055e::f_ImSourceId(WireText(raw.to_vec())).into_inner().0, raw); }
count += 1;
for raw in [&[][..], &[0u16, 65, 0xd800, 0xffff][..]] { assert_eq!(port_brand_4e5af2bb1755::f_WebhookRuleId(WireText(raw.to_vec())).into_inner().0, raw); }
count += 1;
for raw in [&[][..], &[0u16, 65, 0xd800, 0xffff][..]] { assert_eq!(port_brand_4e5af2bb1755::f_WebhookSourceId(WireText(raw.to_vec())).into_inner().0, raw); }
count += 1;
for raw in [&[][..], &[0u16, 65, 0xd800, 0xffff][..]] { assert_eq!(port_brand_4e5af2bb1755::f_WebhookDeliveryId(WireText(raw.to_vec())).into_inner().0, raw); }
count += 1;
for raw in [&[][..], &[0u16, 65, 0xd800, 0xffff][..]] { assert_eq!(port_types_abcc7d84842f::f_FsTargetKey(WireText(raw.to_vec())).into_inner().0, raw); }
count += 1;
for raw in [&[][..], &[0u16, 65, 0xd800, 0xffff][..]] { assert_eq!(port_types_abcc7d84842f::f_FsVersion(WireText(raw.to_vec())).into_inner().0, raw); }
count += 1;
for raw in [&[][..], &[0u16, 65, 0xd800, 0xffff][..]] { assert_eq!(port_brand_dd6afa013d00::f_CommandDefinitionId(WireText(raw.to_vec())).into_inner().0, raw); }
count += 1;
for raw in [&[][..], &[0u16, 65, 0xd800, 0xffff][..]] { assert_eq!(port_brand_dd6afa013d00::f_CommandId(WireText(raw.to_vec())).into_inner().0, raw); }
count += 1;
for raw in [&[][..], &[0u16, 65, 0xd800, 0xffff][..]] { assert_eq!(port_types_b1ba8df0a5ea::f_ApprovalRequestId(WireText(raw.to_vec())).into_inner().0, raw); }
count += 1;
for raw in [&[][..], &[0u16, 65, 0xd800, 0xffff][..]] { assert_eq!(port_brand_8ce26f8934a8::f_JobId(WireText(raw.to_vec())).into_inner().0, raw); }
count += 1;
for raw in [&[][..], &[0u16, 65, 0xd800, 0xffff][..]] { assert_eq!(port_file_id_e5e57274923b::f_DeepSeekFileId(WireText(raw.to_vec())).into_inner().0, raw); }
count += 1;
for raw in [&[][..], &[0u16, 65, 0xd800, 0xffff][..]] { assert_eq!(port_file_id_e5e57274923b::f_DeepSeekFileScope(WireText(raw.to_vec())).into_inner().0, raw); }
count += 1;
for raw in [&[][..], &[0u16, 65, 0xd800, 0xffff][..]] { assert_eq!(port_brand_82c6edbf2c0f::f_RetryId(WireText(raw.to_vec())).into_inner().0, raw); }
count += 1;
for raw in [&[][..], &[0u16, 65, 0xd800, 0xffff][..]] { assert_eq!(port_brand_11ab5567af1f::f_MessageId(WireText(raw.to_vec())).into_inner().0, raw); }
count += 1;
for raw in [&[][..], &[0u16, 65, 0xd800, 0xffff][..]] { assert_eq!(port_brand_11ab5567af1f::f_ToolCallId(WireText(raw.to_vec())).into_inner().0, raw); }
count += 1;
for raw in [&[][..], &[0u16, 65, 0xd800, 0xffff][..]] { assert_eq!(port_brand_11ab5567af1f::f_ProviderRequestId(WireText(raw.to_vec())).into_inner().0, raw); }
count += 1;
for raw in [&[][..], &[0u16, 65, 0xd800, 0xffff][..]] { assert_eq!(port_brand_11ab5567af1f::f_LlmAttemptId(WireText(raw.to_vec())).into_inner().0, raw); }
count += 1;
for raw in [&[][..], &[0u16, 65, 0xd800, 0xffff][..]] { assert_eq!(port_brand_11ab5567af1f::f_ReasoningEffortId(WireText(raw.to_vec())).into_inner().0, raw); }
count += 1;
for raw in [&[][..], &[0u16, 65, 0xd800, 0xffff][..]] { assert_eq!(port_brand_2a132f720d38::f_LspProviderId(WireText(raw.to_vec())).into_inner().0, raw); }
count += 1;
for raw in [&[][..], &[0u16, 65, 0xd800, 0xffff][..]] { assert_eq!(port_cursor_f75c554c5312::f_SessionSearchCursor(WireText(raw.to_vec())).into_inner().0, raw); }
count += 1;
for raw in [&[][..], &[0u16, 65, 0xd800, 0xffff][..]] { assert_eq!(port_revision_097bf29a9845::f_SessionPersistenceRevision(WireText(raw.to_vec())).into_inner().0, raw); }
count += 1;
for raw in [&[][..], &[0u16, 65, 0xd800, 0xffff][..]] { assert_eq!(port_index_2e0651680c30::f_SessionTitleProviderId(WireText(raw.to_vec())).into_inner().0, raw); }
count += 1;
for raw in [&[][..], &[0u16, 65, 0xd800, 0xffff][..]] { assert_eq!(port_types_7a127fe1952f::f_SpillLocator(WireText(raw.to_vec())).into_inner().0, raw); }
count += 1;
for raw in [&[][..], &[0u16, 65, 0xd800, 0xffff][..]] { assert_eq!(port_types_b84207b16b74::f_SubagentRunId(WireText(raw.to_vec())).into_inner().0, raw); }
count += 1;
for raw in [&[][..], &[0u16, 65, 0xd800, 0xffff][..]] { assert_eq!(port_types_3a0be6fa5b73::f_TeamTaskId(WireText(raw.to_vec())).into_inner().0, raw); }
count += 1;
for raw in [&[][..], &[0u16, 65, 0xd800, 0xffff][..]] { assert_eq!(port_types_3a0be6fa5b73::f_TeamMessageId(WireText(raw.to_vec())).into_inner().0, raw); }
count += 1;
for raw in [&[][..], &[0u16, 65, 0xd800, 0xffff][..]] { assert_eq!(port_types_61db74d5a20e::f_WorkflowRunId(WireText(raw.to_vec())).into_inner().0, raw); }
count += 1;
count
}
