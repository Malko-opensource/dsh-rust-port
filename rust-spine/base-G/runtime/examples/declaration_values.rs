// Generated from the manifest. Read compiled Rust values using their actual types.
use serde_json::{json, Value};
trait Primitive { fn encode(self) -> Value; }
impl Primitive for bool { fn encode(self) -> Value { Value::Bool(self) } }
impl Primitive for &[u16] { fn encode(self) -> Value { json!(self) } }
impl Primitive for f64 { fn encode(self) -> Value {
    Value::String(if self.is_nan() { "nan".into() } else { format!("{:016x}", self.to_bits()) })
} }
fn put(out: &mut Vec<Value>, path: &str, name: &str, value: impl Primitive) {
    out.push(json!([path, name, value.encode()]));
}
fn group_0(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_process_shutdown_1df408999718 as source;
    let path = "apps/cli/src/process-shutdown.ts";
    put(out, path, "PROCESS_SHUTDOWN_TIMEOUT_MS", source::C_PROCESS_SHUTDOWN_TIMEOUT_MS);
}
fn group_1(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_shared_texture_6b0de84a2efa as source;
    let path = "apps/desktop-host/src/shared-texture.ts";
    put(out, path, "name", source::C_name);
}
fn group_2(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_desktop_cos_e2092afa1616 as source;
    let path = "apps/desktop-publisher/src/desktop-cos.ts";
    put(out, path, "DESKTOP_COS_REGION", source::C_DESKTOP_COS_REGION);
}
fn group_3(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_fetchers_872f4ea69c51 as source;
    let path = "apps/plugin-market-generator/src/fetchers.ts";
    put(out, path, "PUBLIC_NPM_REGISTRY", source::C_PUBLIC_NPM_REGISTRY);
}
fn group_4(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_files_e9d2c8366991 as source;
    let path = "apps/plugin-market-generator/src/files.ts";
    put(out, path, "MAX_TEXT_FILE_BYTES", source::C_MAX_TEXT_FILE_BYTES);
}
fn group_5(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_protocol_b052a20e0dcd as source;
    let path = "packages/account/deepseek-account/src/protocol.ts";
    put(out, path, "ACCOUNT_TOKEN_HEADER", source::C_ACCOUNT_TOKEN_HEADER);
}
fn group_6(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_8dd9fd6ba5e0 as source;
    let path = "packages/acp/acp/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_7(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_types_bff8ad47a5fd as source;
    let path = "packages/api/session-controller/src/types.ts";
    put(out, path, "SESSION_SEARCH_RESULT_LIMIT", source::C_SESSION_SEARCH_RESULT_LIMIT);
    put(out, path, "SESSION_SEARCH_SNIPPET_MAX_CODE_POINTS", source::C_SESSION_SEARCH_SNIPPET_MAX_CODE_POINTS);
}
fn group_8(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_registry_47e56a9d93ca as source;
    let path = "packages/boot/plugin-manager/src/registry.ts";
    put(out, path, "OFFICIAL_NPM_REGISTRY", source::C_OFFICIAL_NPM_REGISTRY);
    put(out, path, "NPMMIRROR_REGISTRY", source::C_NPMMIRROR_REGISTRY);
}
fn group_9(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_b804191bbb6e as source;
    let path = "packages/bundle/acp-app/src/index.ts";
    put(out, path, "name", source::C_name);
    put(out, path, "ACP_APP_STARTUP_SERVICE", source::C_ACP_APP_STARTUP_SERVICE);
}
fn group_10(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_37f156882637 as source;
    let path = "packages/bundle/headless/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_11(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_json_stream_6675e9ff4d72 as source;
    let path = "packages/bundle/headless/src/json-stream.ts";
    put(out, path, "MAX_STRING_BYTES", source::C_MAX_STRING_BYTES);
    put(out, path, "MAX_EVENT_BYTES", source::C_MAX_EVENT_BYTES);
}
fn group_12(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_startup_d4d4b2994b5d as source;
    let path = "packages/bundle/headless/src/startup.ts";
    put(out, path, "name", source::C_name);
    put(out, path, "HEADLESS_STARTUP_SERVICE", source::C_HEADLESS_STARTUP_SERVICE);
}
fn group_13(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_79bd19bb5d89 as source;
    let path = "packages/bundle/sdk-app/src/index.ts";
    put(out, path, "name", source::C_name);
    put(out, path, "SDK_APP_STARTUP_SERVICE", source::C_SDK_APP_STARTUP_SERVICE);
}
fn group_14(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_59496ba7c07f as source;
    let path = "packages/bundle/web-app/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_15(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_startup_239499f4f004 as source;
    let path = "packages/bundle/web-app/src/startup.ts";
    put(out, path, "name", source::C_name);
    put(out, path, "WEB_STARTUP_SERVICE", source::C_WEB_STARTUP_SERVICE);
}
fn group_16(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_a4ccdb39b4de as source;
    let path = "packages/client/connection/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_17(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_protocol_9b18106d5d5a as source;
    let path = "packages/client/file-upload/src/protocol.ts";
    put(out, path, "FILE_UPLOAD_PATH", source::C_FILE_UPLOAD_PATH);
}
fn group_18(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_a68b2cd06c68 as source;
    let path = "packages/client/hmr/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_19(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_chat_settings_0ce554050422 as source;
    let path = "packages/client/ui-chat/src/chat-settings.ts";
    put(out, path, "CHAT_SETTINGS_NAMESPACE", source::C_CHAT_SETTINGS_NAMESPACE);
    put(out, path, "TRANSCRIPT_VIEW_FIELD", source::C_TRANSCRIPT_VIEW_FIELD);
    put(out, path, "COLLAPSE_TIMING_FIELD", source::C_COLLAPSE_TIMING_FIELD);
    put(out, path, "FOLDED_REPLIES_FIELD", source::C_FOLDED_REPLIES_FIELD);
    put(out, path, "LEGACY_TRANSCRIPT_VIEW_MODE", source::C_LEGACY_TRANSCRIPT_VIEW_MODE);
    put(out, path, "LEGACY_EXPANDED_TRANSCRIPT_VIEW_MODE", source::C_LEGACY_EXPANDED_TRANSCRIPT_VIEW_MODE);
}
fn group_20(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_submission_settings_018c89ce1b98 as source;
    let path = "packages/client/ui-conversation/src/submission-settings.ts";
    put(out, path, "CONVERSATION_SETTINGS_NAMESPACE", source::C_CONVERSATION_SETTINGS_NAMESPACE);
    put(out, path, "BUSY_ENTER_FIELD", source::C_BUSY_ENTER_FIELD);
}
fn group_21(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_changes_1247342155fa as source;
    let path = "packages/client/ui-deliverables/src/changes.ts";
    put(out, path, "CHANGED_FILES_PATH", source::C_CHANGED_FILES_PATH);
    put(out, path, "CHANGES_DIFF_PATH", source::C_CHANGES_DIFF_PATH);
    put(out, path, "CHANGES_OPEN_PATH", source::C_CHANGES_OPEN_PATH);
    put(out, path, "CHANGES_REVIEW_ADDRESS", source::C_CHANGES_REVIEW_ADDRESS);
}
fn group_22(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_contact_config_d7aacf411431 as source;
    let path = "packages/client/ui-settings-account/src/contact-config.ts";
    put(out, path, "CONTACT_CONFIG_GLOBAL", source::C_CONTACT_CONFIG_GLOBAL);
}
fn group_23(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_onboarding_settings_0ab81bb1d07e as source;
    let path = "packages/client/ui-settings-account/src/onboarding-settings.ts";
    put(out, path, "DESKTOP_ONBOARDING_NAMESPACE", source::C_DESKTOP_ONBOARDING_NAMESPACE);
}
fn group_24(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_b08429f2ca1d as source;
    let path = "packages/compaction/command-compact/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_25(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_config_71f158c5f9c0 as source;
    let path = "packages/compaction/compaction-tool-result-pruner/src/config.ts";
    put(out, path, "PRUNE_MARKER", source::C_PRUNE_MARKER);
}
fn group_26(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_08a27acd4727 as source;
    let path = "packages/connector/dingtalk/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_27(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_presentation_7ceb83ecaac4 as source;
    let path = "packages/connector/dingtalk/src/presentation.ts";
    put(out, path, "DINGTALK_PACKAGE", source::C_DINGTALK_PACKAGE);
}
fn group_28(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_release_2b447de8b2b8 as source;
    let path = "packages/connector/dingtalk/src/release.ts";
    put(out, path, "PROGRAM", source::C_PROGRAM);
}
fn group_29(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_cli_b1a29c71f43e as source;
    let path = "packages/connector/feishu/src/cli.ts";
    put(out, path, "PROGRAM", source::C_PROGRAM);
}
fn group_30(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_d3364b12cc59 as source;
    let path = "packages/connector/feishu/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_31(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_presentation_84d7cba65b5a as source;
    let path = "packages/connector/feishu/src/presentation.ts";
    put(out, path, "FEISHU_PACKAGE", source::C_FEISHU_PACKAGE);
}
fn group_32(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_f0d8c3b86451 as source;
    let path = "packages/connector/linear/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_33(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_44e58ad363fd as source;
    let path = "packages/connector/notion/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_34(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_53482b71149f as source;
    let path = "packages/connector/tencent-docs/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_35(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_directory_105892b349c3 as source;
    let path = "packages/connector/tencent-meeting/src/directory.ts";
    put(out, path, "PROGRAM", source::C_PROGRAM);
}
fn group_36(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_bf9b5b08d845 as source;
    let path = "packages/connector/tencent-meeting/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_37(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_presentation_0441ac644d08 as source;
    let path = "packages/connector/tencent-meeting/src/presentation.ts";
    put(out, path, "TENCENT_MEETING_PACKAGE", source::C_TENCENT_MEETING_PACKAGE);
}
fn group_38(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_directory_8424a2b97411 as source;
    let path = "packages/connector/wecom/src/directory.ts";
    put(out, path, "PROGRAM", source::C_PROGRAM);
}
fn group_39(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_8726ac71a705 as source;
    let path = "packages/connector/wecom/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_40(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_presentation_a25fa38900b4 as source;
    let path = "packages/connector/wecom/src/presentation.ts";
    put(out, path, "WECOM_PACKAGE", source::C_WECOM_PACKAGE);
}
fn group_41(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_state_d68b4652d7fa as source;
    let path = "packages/context/agent-instructions/src/state.ts";
    put(out, path, "name", source::C_name);
}
fn group_42(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_31ad5d404519 as source;
    let path = "packages/context/file-reference/src/index.ts";
    put(out, path, "FILE_REFERENCE_PROMPT", source::C_FILE_REFERENCE_PROMPT);
}
fn group_43(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_bb19c79c31f1 as source;
    let path = "packages/context/harness-dev-context/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_44(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_config_9af5f243f089 as source;
    let path = "packages/context/session-reference/src/config.ts";
    put(out, path, "MAX_REFERENCES", source::C_MAX_REFERENCES);
    put(out, path, "DEFAULT_CANDIDATE_LIMIT", source::C_DEFAULT_CANDIDATE_LIMIT);
    put(out, path, "DEFAULT_MAX_REFERENCE_BYTES", source::C_DEFAULT_MAX_REFERENCE_BYTES);
}
fn group_45(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_spill_08c0ea3e836a as source;
    let path = "packages/context/session-reference/src/spill.ts";
    put(out, path, "REFERENCE_WARNING", source::C_REFERENCE_WARNING);
}
fn group_46(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_54c23a1fa689 as source;
    let path = "packages/context/time-context/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_47(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_caf737143f6f as source;
    let path = "packages/context/tmux-context/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_48(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_5bd024c46633 as source;
    let path = "packages/core/agent-loop/src/index.ts";
    put(out, path, "CONFIGURED_AGENT_IDENTITIES_KEY", source::C_CONFIGURED_AGENT_IDENTITIES_KEY);
}
fn group_49(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_c55edc6762f2 as source;
    let path = "packages/core/agent-tool-presentation/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_50(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_repair_e5f2cc721e24 as source;
    let path = "packages/core/session/src/repair.ts";
    put(out, path, "TOOL_NOT_STARTED", source::C_TOOL_NOT_STARTED);
    put(out, path, "TOOL_OUTCOME_UNKNOWN", source::C_TOOL_OUTCOME_UNKNOWN);
}
fn group_51(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_fc946a747abe as source;
    let path = "packages/core/tool-registry-native/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_52(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_57024dcf225b as source;
    let path = "packages/core/tool-registry-ptc/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_53(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_batch_56bc61713d38 as source;
    let path = "packages/core/tools/src/batch.ts";
    put(out, path, "DEFAULT_MAX_PARALLEL_TOOL_CALLS", source::C_DEFAULT_MAX_PARALLEL_TOOL_CALLS);
}
fn group_54(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_contracts_1ec37cc93711 as source;
    let path = "packages/core/tools/src/contracts.ts";
    put(out, path, "RUN_CODE_NAME", source::C_RUN_CODE_NAME);
    put(out, path, "TOOL_ABORTED", source::C_TOOL_ABORTED);
    put(out, path, "TOOL_ABORTED_BEFORE_DISPATCH", source::C_TOOL_ABORTED_BEFORE_DISPATCH);
}
fn group_55(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_5ecd33b09bab as source;
    let path = "packages/deliverables/deliverable-file-references/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_56(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_d899cdef4f79 as source;
    let path = "packages/deliverables/tool-present/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_57(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_496b51a540da as source;
    let path = "packages/deliverables/workspace-changes/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_58(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_3ede261ad6b1 as source;
    let path = "packages/document/tool-document/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_59(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_991c9f341675 as source;
    let path = "packages/experimental/auto-review/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_60(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_93a5bf0de219 as source;
    let path = "packages/experimental/browser-use-chrome-devtools-mcp/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_61(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_28d8774f2e04 as source;
    let path = "packages/experimental/browser-use-playwright-mcp/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_62(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_81796a92ff1c as source;
    let path = "packages/experimental/browser-use-stagehand-native/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_63(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_host_ops_88d7d17306dc as source;
    let path = "packages/experimental/claude-code-mods/src/host-ops.ts";
    put(out, path, "FS_MAX_BYTES", source::C_FS_MAX_BYTES);
    put(out, path, "STORE_MAX_BYTES", source::C_STORE_MAX_BYTES);
    put(out, path, "HTTP_MAX_BYTES", source::C_HTTP_MAX_BYTES);
}
fn group_64(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_branch_name_bff289a26a8f as source;
    let path = "packages/experimental/client-ui-forge/src/branch-name.ts";
    put(out, path, "LOCAL_REF_PREFIX", source::C_LOCAL_REF_PREFIX);
    put(out, path, "REMOTE_REF_PREFIX", source::C_REMOTE_REF_PREFIX);
}
fn group_65(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_layers_3e0fc1ae7997 as source;
    let path = "packages/experimental/client-ui-forge/src/layers.ts";
    put(out, path, "ATTRIBUTES_PATH", source::C_ATTRIBUTES_PATH);
    put(out, path, "LAYER_ATTRIBUTE", source::C_LAYER_ATTRIBUTE);
}
fn group_66(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_worktree_509a7e08caa1 as source;
    let path = "packages/experimental/client-ui-forge/src/worktree.ts";
    put(out, path, "WORKTREE_RECORD", source::C_WORKTREE_RECORD);
}
fn group_67(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_93a0ba880c52 as source;
    let path = "packages/experimental/computer-use-cua-driver-mcp/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_68(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_23e2c71743bf as source;
    let path = "packages/experimental/computer-use-cua-driver-native/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_69(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_guidance_a4db09c18ac0 as source;
    let path = "packages/experimental/cua-macos/src/guidance.ts";
    put(out, path, "PLATFORM_GUIDANCE", source::C_PLATFORM_GUIDANCE);
}
fn group_70(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_898c02e62a19 as source;
    let path = "packages/experimental/cua-macos/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_71(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_aa59c0fabe1d as source;
    let path = "packages/experimental/cua-mcp/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_72(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_guidance_55cf849f71bd as source;
    let path = "packages/experimental/cua-windows/src/guidance.ts";
    put(out, path, "PLATFORM_GUIDANCE", source::C_PLATFORM_GUIDANCE);
}
fn group_73(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_f6d611f643fc as source;
    let path = "packages/experimental/cua-windows/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_74(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_format_edaeda1d397f as source;
    let path = "packages/experimental/deepseek-chat-import/src/format.ts";
    put(out, path, "SUPPORTED_EXPORT_FORMAT_VERSION", source::C_SUPPORTED_EXPORT_FORMAT_VERSION);
}
fn group_75(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_protocol_7c0fddc66c66 as source;
    let path = "packages/experimental/deepseek-chat-import/src/protocol.ts";
    put(out, path, "UPLOAD_PATH", source::C_UPLOAD_PATH);
}
fn group_76(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_4b3164df9bba as source;
    let path = "packages/experimental/environment-local/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_77(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_59caa71e3998 as source;
    let path = "packages/experimental/environment-ssh-config/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_78(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_840f6edae6d5 as source;
    let path = "packages/experimental/environment-ssh/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_79(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_protocol_89729a06b494 as source;
    let path = "packages/experimental/environment/src/protocol.ts";
    put(out, path, "ENVIRONMENT_PROTOCOL_VERSION", source::C_ENVIRONMENT_PROTOCOL_VERSION);
    put(out, path, "MIN_LIMIT_BYTES", source::C_MIN_LIMIT_BYTES);
}
fn group_80(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_commits_d5eaee488b87 as source;
    let path = "packages/experimental/forge-github/src/commits.ts";
    put(out, path, "COMMITS_QUERY", source::C_COMMITS_QUERY);
}
fn group_81(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_5f5cf3e13fbb as source;
    let path = "packages/experimental/forge-github/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_82(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_overview_3782f505fa03 as source;
    let path = "packages/experimental/forge-github/src/overview.ts";
    put(out, path, "REQUEST_REVIEWS_MUTATION", source::C_REQUEST_REVIEWS_MUTATION);
    put(out, path, "REQUEST_BOT_REVIEWS_MUTATION", source::C_REQUEST_BOT_REVIEWS_MUTATION);
    put(out, path, "UPDATE_BRANCH_MUTATION", source::C_UPDATE_BRANCH_MUTATION);
    put(out, path, "ENABLE_AUTO_MERGE_MUTATION", source::C_ENABLE_AUTO_MERGE_MUTATION);
    put(out, path, "DISABLE_AUTO_MERGE_MUTATION", source::C_DISABLE_AUTO_MERGE_MUTATION);
}
fn group_83(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_pull_request_node_bdca0ca65ab9 as source;
    let path = "packages/experimental/forge-github/src/pull-request-node.ts";
    put(out, path, "PULL_REQUEST_NODE_QUERY", source::C_PULL_REQUEST_NODE_QUERY);
}
fn group_84(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_review_writes_affacbe9f2a8 as source;
    let path = "packages/experimental/forge-github/src/review-writes.ts";
    put(out, path, "ADD_REVIEW_MUTATION", source::C_ADD_REVIEW_MUTATION);
    put(out, path, "ADD_THREAD_MUTATION", source::C_ADD_THREAD_MUTATION);
    put(out, path, "REPLY_MUTATION", source::C_REPLY_MUTATION);
    put(out, path, "RESOLVE_MUTATION", source::C_RESOLVE_MUTATION);
    put(out, path, "UNRESOLVE_MUTATION", source::C_UNRESOLVE_MUTATION);
    put(out, path, "EDIT_COMMENT_MUTATION", source::C_EDIT_COMMENT_MUTATION);
    put(out, path, "DELETE_COMMENT_MUTATION", source::C_DELETE_COMMENT_MUTATION);
    put(out, path, "SUBMIT_REVIEW_MUTATION", source::C_SUBMIT_REVIEW_MUTATION);
    put(out, path, "DELETE_REVIEW_MUTATION", source::C_DELETE_REVIEW_MUTATION);
}
fn group_85(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_viewed_3f838f3e1879 as source;
    let path = "packages/experimental/forge-github/src/viewed.ts";
    put(out, path, "VIEWED_QUERY", source::C_VIEWED_QUERY);
    put(out, path, "MARK_VIEWED_MUTATION", source::C_MARK_VIEWED_MUTATION);
    put(out, path, "UNMARK_VIEWED_MUTATION", source::C_UNMARK_VIEWED_MUTATION);
}
fn group_86(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_viewer_dcb3b26b80b0 as source;
    let path = "packages/experimental/forge-github/src/viewer.ts";
    put(out, path, "VIEWER_COUNT_QUERY", source::C_VIEWER_COUNT_QUERY);
}
fn group_87(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_15121e90ac94 as source;
    let path = "packages/experimental/forge-gitlab/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_88(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_overview_398ed7d1577d as source;
    let path = "packages/experimental/forge-gitlab/src/overview.ts";
    put(out, path, "SET_REVIEWERS_MUTATION", source::C_SET_REVIEWERS_MUTATION);
    put(out, path, "REREVIEW_MUTATION", source::C_REREVIEW_MUTATION);
    put(out, path, "CANDIDATES_QUERY", source::C_CANDIDATES_QUERY);
    put(out, path, "AUTO_MERGE_MUTATION", source::C_AUTO_MERGE_MUTATION);
}
fn group_89(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_status_541e9cc89fcb as source;
    let path = "packages/experimental/forge-gitlab/src/status.ts";
    put(out, path, "PEOPLE_PAGE", source::C_PEOPLE_PAGE);
    put(out, path, "POLL_JOBS", source::C_POLL_JOBS);
    put(out, path, "JOB_PAGE", source::C_JOB_PAGE);
}
fn group_90(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_viewer_4e495988ff86 as source;
    let path = "packages/experimental/forge-gitlab/src/viewer.ts";
    put(out, path, "VIEWER_PAGE", source::C_VIEWER_PAGE);
    put(out, path, "VIEWER_NAME_QUERY", source::C_VIEWER_NAME_QUERY);
}
fn group_91(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_commands_5b7acaec162b as source;
    let path = "packages/experimental/forge-session/src/commands.ts";
    put(out, path, "FORGE_CHANGE_REQUESTS_VERSION", source::C_FORGE_CHANGE_REQUESTS_VERSION);
}
fn group_92(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_projection_c68e04184db1 as source;
    let path = "packages/experimental/forge-session/src/projection.ts";
    put(out, path, "BINDING_RECORD", source::C_BINDING_RECORD);
}
fn group_93(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_native_67ae455cc86f as source;
    let path = "packages/experimental/frame-forwarding/src/host/native.ts";
    put(out, path, "FRAME_FORWARDING_PROTOCOL_VERSION", source::C_FRAME_FORWARDING_PROTOCOL_VERSION);
}
fn group_94(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_events_e4aac02416c3 as source;
    let path = "packages/experimental/hook-protocol/src/events.ts";
    put(out, path, "DEFAULT_STDERR_SUMMARY_MAX_CHARS", source::C_DEFAULT_STDERR_SUMMARY_MAX_CHARS);
}
fn group_95(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_runner_980ad9de10d0 as source;
    let path = "packages/experimental/hook-protocol/src/runner.ts";
    put(out, path, "DEFAULT_HOOK_TIMEOUT_MS", source::C_DEFAULT_HOOK_TIMEOUT_MS);
}
fn group_96(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_055ae98f727e as source;
    let path = "packages/experimental/hooks-claude-code/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_97(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_5c16db0968bf as source;
    let path = "packages/experimental/hooks-codex/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_98(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_commands_a90c59f374c4 as source;
    let path = "packages/experimental/im-session-commands/src/commands.ts";
    put(out, path, "BY", source::C_BY);
}
fn group_99(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_a3aaebffa4e4 as source;
    let path = "packages/experimental/im-session-commands/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_100(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_config_ecaf8a49076d as source;
    let path = "packages/experimental/im/src/config.ts";
    put(out, path, "DEFAULT_DISPATCHER_PROMPT", source::C_DEFAULT_DISPATCHER_PROMPT);
}
fn group_101(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_dispatcher_1b23e27fe574 as source;
    let path = "packages/experimental/im/src/dispatcher.ts";
    put(out, path, "DISPATCHER_KEY", source::C_DISPATCHER_KEY);
    put(out, path, "DISPATCHER_OWNER", source::C_DISPATCHER_OWNER);
}
fn group_102(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_intake_e2313a2ac40f as source;
    let path = "packages/experimental/im/src/intake.ts";
    put(out, path, "DELIVERY_ENVELOPE_BYTES", source::C_DELIVERY_ENVELOPE_BYTES);
}
fn group_103(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_outputs_53152fbc61ca as source;
    let path = "packages/experimental/im/src/outputs.ts";
    put(out, path, "NO_OUTPUT", source::C_NO_OUTPUT);
}
fn group_104(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_31b89c306990 as source;
    let path = "packages/experimental/inspector/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_105(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_model_0cb0c690ba55 as source;
    let path = "packages/experimental/inspector/src/shared/cordis/model.ts";
    put(out, path, "CORDIS_RUNTIME_TREE_SCHEMA_VERSION", source::C_CORDIS_RUNTIME_TREE_SCHEMA_VERSION);
}
fn group_106(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_snapshot_3e4cb1cb3135 as source;
    let path = "packages/experimental/inspector/src/shared/cordis/snapshot.ts";
    put(out, path, "CORDIS_TREE_SCHEMA_VERSION", source::C_CORDIS_TREE_SCHEMA_VERSION);
    put(out, path, "CORDIS_TREE_MAX_DEPTH", source::C_CORDIS_TREE_MAX_DEPTH);
}
fn group_107(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_web_1cf77c1756a4 as source;
    let path = "packages/experimental/inspector/src/shared/web.ts";
    put(out, path, "INSPECTOR_BOOTSTRAP_PATH", source::C_INSPECTOR_BOOTSTRAP_PATH);
    put(out, path, "INSPECTOR_CLIENT_QUERY", source::C_INSPECTOR_CLIENT_QUERY);
}
fn group_108(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_keys_469791d58541 as source;
    let path = "packages/experimental/liveshare-protocol/src/identity/keys.ts";
    put(out, path, "IDENTITY_TENANT_PLACEHOLDER", source::C_IDENTITY_TENANT_PLACEHOLDER);
}
fn group_109(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_tunnel_protocol_ef7581a6b8cd as source;
    let path = "packages/experimental/liveshare-protocol/src/tunnel-protocol.ts";
    put(out, path, "LIVESHARE_PROTOCOL_VERSION", source::C_LIVESHARE_PROTOCOL_VERSION);
}
fn group_110(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_viewer_carrier_55ba50eb73bd as source;
    let path = "packages/experimental/liveshare-protocol/src/viewer-carrier.ts";
    put(out, path, "LIVESHARE_VIEWER_GLOBAL", source::C_LIVESHARE_VIEWER_GLOBAL);
}
fn group_111(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_fork_lineage_27c944c3e213 as source;
    let path = "packages/experimental/liveshare/src/fork-lineage.ts";
    put(out, path, "FORK_LINEAGE_KEY", source::C_FORK_LINEAGE_KEY);
}
fn group_112(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_fork_errors_261df282cb45 as source;
    let path = "packages/experimental/liveshare/src/host/fork-errors.ts";
    put(out, path, "LIVESHARE_FORK_DENIED_ERROR_NAME", source::C_LIVESHARE_FORK_DENIED_ERROR_NAME);
}
fn group_113(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_owner_host_claim_4c1b33316ae3 as source;
    let path = "packages/experimental/liveshare/src/host/owner-host-claim.ts";
    put(out, path, "OWNER_HOST_CLAIM_FILENAME", source::C_OWNER_HOST_CLAIM_FILENAME);
}
fn group_114(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_share_host_f9ff66bfaf43 as source;
    let path = "packages/experimental/liveshare/src/host/share-host.ts";
    put(out, path, "name", source::C_name);
}
fn group_115(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_shared_tools_35cbd779fabe as source;
    let path = "packages/experimental/liveshare/src/host/shared-tools.ts";
    put(out, path, "RUN_CODE_NAME", source::C_RUN_CODE_NAME);
}
fn group_116(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_viewer_lifecycle_56d010d0a2db as source;
    let path = "packages/experimental/liveshare/src/host/viewer-lifecycle.ts";
    put(out, path, "VIEWER_STREAM_IDLE_TTL_MS", source::C_VIEWER_STREAM_IDLE_TTL_MS);
}
fn group_117(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_relay_refusal_6e46d7b85d18 as source;
    let path = "packages/experimental/liveshare/src/owner-gateway/relay-refusal.ts";
    put(out, path, "RELAY_TRANSIENT_ATTEMPT_LIMIT", source::C_RELAY_TRANSIENT_ATTEMPT_LIMIT);
    put(out, path, "RELAY_TRANSIENT_WINDOW_MS", source::C_RELAY_TRANSIENT_WINDOW_MS);
}
fn group_118(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_retry_backoff_ab5ff6aeece0 as source;
    let path = "packages/experimental/liveshare/src/owner-gateway/retry-backoff.ts";
    put(out, path, "RETRY_BACKOFF_MAX_MS", source::C_RETRY_BACKOFF_MAX_MS);
    put(out, path, "RESTART_BACKOFF_MAX_MS", source::C_RESTART_BACKOFF_MAX_MS);
    put(out, path, "RETRY_STABLE_MS", source::C_RETRY_STABLE_MS);
}
fn group_119(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_viewer_channel_5b22db812a47 as source;
    let path = "packages/experimental/liveshare/src/viewer-channel.ts";
    put(out, path, "LIVESHARE_VIEWER_GLOBAL", source::C_LIVESHARE_VIEWER_GLOBAL);
    put(out, path, "VIEWER_READ_ONLY_CODE", source::C_VIEWER_READ_ONLY_CODE);
}
fn group_120(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_c59e5dcdb449 as source;
    let path = "packages/experimental/llm-mock/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_121(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_a7ef65925412 as source;
    let path = "packages/experimental/sandbox-policy-git/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_122(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_64ffe137dec9 as source;
    let path = "packages/experimental/session-title-all-prompts-llm/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_123(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_40dc4fdb7e63 as source;
    let path = "packages/experimental/skill-badge/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_124(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_f97070c0b1c3 as source;
    let path = "packages/experimental/speech-to-text-deepseek/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_125(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_9da2b8d59454 as source;
    let path = "packages/experimental/speech-to-text-sensevoice/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_126(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_4a9169e57597 as source;
    let path = "packages/experimental/subagent-oar/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_127(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_backend_028cca1cc235 as source;
    let path = "packages/experimental/terminal-panel/src/backend.ts";
    put(out, path, "SUBAGENT_REFUSAL", source::C_SUBAGENT_REFUSAL);
}
fn group_128(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_13eca123251a as source;
    let path = "packages/experimental/terminal-panel/src/index.ts";
    put(out, path, "name", source::C_name);
    put(out, path, "GUIDANCE", source::C_GUIDANCE);
}
fn group_129(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_session_363d515719be as source;
    let path = "packages/experimental/terminal-panel/src/session.ts";
    put(out, path, "TAKEN_OVER", source::C_TAKEN_OVER);
    put(out, path, "POLICY_CHANGED", source::C_POLICY_CHANGED);
}
fn group_130(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_tools_18b7f4f6b691 as source;
    let path = "packages/experimental/terminal-panel/src/tools.ts";
    put(out, path, "SUBAGENT_USER_TERMINALS", source::C_SUBAGENT_USER_TERMINALS);
}
fn group_131(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_220c5df3d2fb as source;
    let path = "packages/experimental/text-to-speech-deepseek/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_132(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_checkpoint_c6339c49b56a as source;
    let path = "packages/experimental/timeline/src/checkpoint.ts";
    put(out, path, "CHECKPOINT_BYTES", source::C_CHECKPOINT_BYTES);
}
fn group_133(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_controls_627b6abf9f37 as source;
    let path = "packages/experimental/timeline/src/controls.ts";
    put(out, path, "CONTROL_WAIT_MS", source::C_CONTROL_WAIT_MS);
}
fn group_134(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_b3b2604c66eb as source;
    let path = "packages/experimental/timeline/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_135(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_policy_978d4136bba4 as source;
    let path = "packages/experimental/timeline/src/policy.ts";
    put(out, path, "HISTORY_MS", source::C_HISTORY_MS);
}
fn group_136(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_prompt_0e18345e49b4 as source;
    let path = "packages/experimental/timeline/src/prompt.ts";
    put(out, path, "reportStyle", source::C_reportStyle);
}
fn group_137(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_protocol_0556e2427f6c as source;
    let path = "packages/experimental/timeline/src/protocol.ts";
    put(out, path, "TIMELINE_CHANNEL", source::C_TIMELINE_CHANNEL);
    put(out, path, "TIMELINE_EDIT", source::C_TIMELINE_EDIT);
    put(out, path, "TIMELINE_LOCALE", source::C_TIMELINE_LOCALE);
}
fn group_138(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_8db9e0916bce as source;
    let path = "packages/experimental/tool-session-query/src/index.ts";
    put(out, path, "name", source::C_name);
    put(out, path, "DEFAULT_MAX_SEARCH_RESULTS", source::C_DEFAULT_MAX_SEARCH_RESULTS);
    put(out, path, "DEFAULT_SEARCH_TIMEOUT_MS", source::C_DEFAULT_SEARCH_TIMEOUT_MS);
}
fn group_139(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_8fc278acbd4e as source;
    let path = "packages/experimental/tool-subagent-oar/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_140(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_b420d6c404d7 as source;
    let path = "packages/experimental/tool-terminal/src/index.ts";
    put(out, path, "name", source::C_name);
    put(out, path, "DEFAULT_MAX_RESULT_BYTES", source::C_DEFAULT_MAX_RESULT_BYTES);
    put(out, path, "MIN_MAX_RESULT_BYTES", source::C_MIN_MAX_RESULT_BYTES);
}
fn group_141(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_a27df443001c as source;
    let path = "packages/experimental/tool-worktree/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_142(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_f4f8dee8b461 as source;
    let path = "packages/experimental/webhook-github/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_143(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_fixture_manifest_d72cdad2aea0 as source;
    let path = "packages/experimental/webworker-runtime/src/fixture-manifest.ts";
    put(out, path, "PREVIEW_FIXTURE_MANIFEST_VERSION", source::C_PREVIEW_FIXTURE_MANIFEST_VERSION);
    put(out, path, "PREVIEW_FIXTURE_MANIFEST_FILE", source::C_PREVIEW_FIXTURE_MANIFEST_FILE);
}
fn group_144(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_strict_dd500caca145 as source;
    let path = "packages/experimental/webworker-runtime/src/node/builtin_modules/implemented/assert/strict.ts";
    put(out, path, "__esModule", source::C___esModule);
}
fn group_145(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_buffer_5db6cdbba5b8 as source;
    let path = "packages/experimental/webworker-runtime/src/node/builtin_modules/implemented/buffer.ts";
    put(out, path, "__esModule", source::C___esModule);
}
fn group_146(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_child_process_247f54895f58 as source;
    let path = "packages/experimental/webworker-runtime/src/node/builtin_modules/implemented/child_process.ts";
    put(out, path, "__esModule", source::C___esModule);
}
fn group_147(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_crypto_1755e4a172ad as source;
    let path = "packages/experimental/webworker-runtime/src/node/builtin_modules/implemented/crypto.ts";
    put(out, path, "__esModule", source::C___esModule);
}
fn group_148(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_events_9bad483b3d12 as source;
    let path = "packages/experimental/webworker-runtime/src/node/builtin_modules/implemented/events.ts";
    put(out, path, "__esModule", source::C___esModule);
}
fn group_149(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_fs_bd77e5194afb as source;
    let path = "packages/experimental/webworker-runtime/src/node/builtin_modules/implemented/fs.ts";
    put(out, path, "__esModule", source::C___esModule);
}
fn group_150(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_promises_d92afd0dfc5a as source;
    let path = "packages/experimental/webworker-runtime/src/node/builtin_modules/implemented/fs/promises.ts";
    put(out, path, "__esModule", source::C___esModule);
}
fn group_151(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_http_312734b545fe as source;
    let path = "packages/experimental/webworker-runtime/src/node/builtin_modules/implemented/http.ts";
    put(out, path, "__esModule", source::C___esModule);
}
fn group_152(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_module_8cc78bdcbf0c as source;
    let path = "packages/experimental/webworker-runtime/src/node/builtin_modules/implemented/module.ts";
    put(out, path, "__esModule", source::C___esModule);
}
fn group_153(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_path_2dc9188639bf as source;
    let path = "packages/experimental/webworker-runtime/src/node/builtin_modules/implemented/path.ts";
    put(out, path, "sep", source::C_sep);
    put(out, path, "delimiter", source::C_delimiter);
}
fn group_154(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_perf_hooks_9ef0dccf8bf9 as source;
    let path = "packages/experimental/webworker-runtime/src/node/builtin_modules/implemented/perf_hooks.ts";
    put(out, path, "__esModule", source::C___esModule);
}
fn group_155(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_stream_4cf0283ef0cf as source;
    let path = "packages/experimental/webworker-runtime/src/node/builtin_modules/implemented/stream.ts";
    put(out, path, "__esModule", source::C___esModule);
}
fn group_156(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_promises_ccc0a81838f6 as source;
    let path = "packages/experimental/webworker-runtime/src/node/builtin_modules/implemented/stream/promises.ts";
    put(out, path, "__esModule", source::C___esModule);
}
fn group_157(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_string_decoder_5019f3fb2017 as source;
    let path = "packages/experimental/webworker-runtime/src/node/builtin_modules/implemented/string_decoder.ts";
    put(out, path, "__esModule", source::C___esModule);
}
fn group_158(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_promises_4181508614c5 as source;
    let path = "packages/experimental/webworker-runtime/src/node/builtin_modules/implemented/timers/promises.ts";
    put(out, path, "__esModule", source::C___esModule);
}
fn group_159(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_url_b2a03ba56529 as source;
    let path = "packages/experimental/webworker-runtime/src/node/builtin_modules/implemented/url.ts";
    put(out, path, "__esModule", source::C___esModule);
}
fn group_160(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_util_e0adef522410 as source;
    let path = "packages/experimental/webworker-runtime/src/node/builtin_modules/implemented/util.ts";
    put(out, path, "__esModule", source::C___esModule);
}
fn group_161(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_types_369519a1f763 as source;
    let path = "packages/experimental/webworker-runtime/src/node/builtin_modules/implemented/util/types.ts";
    put(out, path, "__esModule", source::C___esModule);
}
fn group_162(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_zlib_53031fe3d9a4 as source;
    let path = "packages/experimental/webworker-runtime/src/node/builtin_modules/implemented/zlib.ts";
    put(out, path, "__esModule", source::C___esModule);
}
fn group_163(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_promises_1ad5d6c85b72 as source;
    let path = "packages/experimental/webworker-runtime/src/node/builtin_modules/mock/dns/promises.ts";
    put(out, path, "__esModule", source::C___esModule);
}
fn group_164(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_https_3ca3fdeca4bc as source;
    let path = "packages/experimental/webworker-runtime/src/node/builtin_modules/mock/https.ts";
    put(out, path, "__esModule", source::C___esModule);
}
fn group_165(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_repl_0a621e840e35 as source;
    let path = "packages/experimental/webworker-runtime/src/node/builtin_modules/mock/repl.ts";
    put(out, path, "__esModule", source::C___esModule);
}
fn group_166(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_sqlite_b56a9afd0f22 as source;
    let path = "packages/experimental/webworker-runtime/src/node/builtin_modules/mock/sqlite.ts";
    put(out, path, "__esModule", source::C___esModule);
}
fn group_167(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_vm_92971e4d65d2 as source;
    let path = "packages/experimental/webworker-runtime/src/node/builtin_modules/mock/vm.ts";
    put(out, path, "__esModule", source::C___esModule);
}
fn group_168(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_worker_threads_010abf0b7b3f as source;
    let path = "packages/experimental/webworker-runtime/src/node/builtin_modules/mock/worker_threads.ts";
    put(out, path, "isMainThread", source::C_isMainThread);
    put(out, path, "threadId", source::C_threadId);
    put(out, path, "__esModule", source::C___esModule);
}
fn group_169(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_got_02c386efaad5 as source;
    let path = "packages/experimental/webworker-runtime/src/node/external_packages/got.ts";
    put(out, path, "__esModule", source::C___esModule);
}
fn group_170(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_koffi_3d470c62979c as source;
    let path = "packages/experimental/webworker-runtime/src/node/external_packages/koffi.ts";
    put(out, path, "__esModule", source::C___esModule);
}
fn group_171(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_node_addon_system_flock_f275fc42a743 as source;
    let path = "packages/experimental/webworker-runtime/src/node/external_packages/node-addon-system-flock.ts";
    put(out, path, "__esModule", source::C___esModule);
}
fn group_172(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_node_pty_0194b25b5ade as source;
    let path = "packages/experimental/webworker-runtime/src/node/external_packages/node-pty.ts";
    put(out, path, "__esModule", source::C___esModule);
}
fn group_173(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_pi_ai_119077228ebe as source;
    let path = "packages/experimental/webworker-runtime/src/node/external_packages/pi-ai.ts";
    put(out, path, "__esModule", source::C___esModule);
}
fn group_174(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_pi_coding_agent_ea7f7f5cc49f as source;
    let path = "packages/experimental/webworker-runtime/src/node/external_packages/pi-coding-agent.ts";
    put(out, path, "__esModule", source::C___esModule);
}
fn group_175(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_sharp_2d8ede8110ff as source;
    let path = "packages/experimental/webworker-runtime/src/node/external_packages/sharp.ts";
    put(out, path, "__esModule", source::C___esModule);
}
fn group_176(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_ws_0571b2d52874 as source;
    let path = "packages/experimental/webworker-runtime/src/node/external_packages/ws.ts";
    put(out, path, "__esModule", source::C___esModule);
}
fn group_177(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_paths_dd46e22dd433 as source;
    let path = "packages/experimental/webworker-runtime/src/storage/paths.ts";
    put(out, path, "DSH_ROOT", source::C_DSH_ROOT);
}
fn group_178(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_tunnel_6918ab8007be as source;
    let path = "packages/experimental/webworker-runtime/src/transport/tunnel.ts";
    put(out, path, "API_PREFIX", source::C_API_PREFIX);
    put(out, path, "SYNTHETIC_HOST", source::C_SYNTHETIC_HOST);
}
fn group_179(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_worker_host_b3b57a60c6b2 as source;
    let path = "packages/experimental/webworker-runtime/src/worker-host.ts";
    put(out, path, "DEFAULT_PORT", source::C_DEFAULT_PORT);
}
fn group_180(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_projection_87737ab7eb5c as source;
    let path = "packages/experimental/worktree/src/projection.ts";
    put(out, path, "CREATED_RECORD", source::C_CREATED_RECORD);
    put(out, path, "ENTERED_RECORD", source::C_ENTERED_RECORD);
}
fn group_181(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_97cc1026b3eb as source;
    let path = "packages/extensions/creation-recommendations/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_182(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_5cfc1b44817c as source;
    let path = "packages/extensions/plugin-recommendations/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_183(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_d99f1a4b1a2d as source;
    let path = "packages/extensions/tool-cordis/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_184(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_873aeebe37db as source;
    let path = "packages/feedback/command-feedback/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_185(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_glob_c50b70bfec29 as source;
    let path = "packages/fs/tool-fs-search/src/glob.ts";
    put(out, path, "GLOB_MAX_RESULTS", source::C_GLOB_MAX_RESULTS);
}
fn group_186(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_7b4eee38d663 as source;
    let path = "packages/fs/tool-fs-search/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_187(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_search_core_75ab92d2b9ec as source;
    let path = "packages/fs/tool-fs-search/src/search-core.ts";
    put(out, path, "SEARCH_STDERR_MAX_BYTES", source::C_SEARCH_STDERR_MAX_BYTES);
}
fn group_188(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_diff_88dd40bbbdff as source;
    let path = "packages/fs/tool-fs/src/diff.ts";
    put(out, path, "DIFF_CONTEXT", source::C_DIFF_CONTEXT);
}
fn group_189(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_7c5717cc0ac0 as source;
    let path = "packages/goal/command-goal/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_190(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_3958f5dce1bd as source;
    let path = "packages/goal/goal-round-driver/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_191(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_runtime_dc6debb91e83 as source;
    let path = "packages/goal/goal/src/runtime.ts";
    put(out, path, "GOAL_CHANGE_VERSION", source::C_GOAL_CHANGE_VERSION);
}
fn group_192(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_9827c54e514f as source;
    let path = "packages/guard/timeout-policy/src/index.ts";
    put(out, path, "TOOL_TIMEOUT", source::C_TOOL_TIMEOUT);
    put(out, path, "name", source::C_name);
}
fn group_193(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_2948372ad66b as source;
    let path = "packages/host/authentication-desktop/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_194(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_6dc4abf1e503 as source;
    let path = "packages/host/authentication-token/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_195(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_win32_dialog_logic_abde4e3246e7 as source;
    let path = "packages/host/directory-picker-native/src/win32-dialog-logic.ts";
    put(out, path, "HRESULT_CANCELLED", source::C_HRESULT_CANCELLED);
    put(out, path, "FOS_PICKFOLDERS", source::C_FOS_PICKFOLDERS);
    put(out, path, "FOS_FORCEFILESYSTEM", source::C_FOS_FORCEFILESYSTEM);
    put(out, path, "FOS_NOCHANGEDIR", source::C_FOS_NOCHANGEDIR);
}
fn group_196(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_win32_dialog_28c77955a825 as source;
    let path = "packages/host/directory-picker-native/src/win32-dialog.ts";
    put(out, path, "DIALOG_TITLE", source::C_DIALOG_TITLE);
}
fn group_197(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_03726e77f63d as source;
    let path = "packages/host/frontend-static/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_198(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_catalog_99b4c4d1d406 as source;
    let path = "packages/host/open-in-app/src/catalog.ts";
    put(out, path, "PATH_TOKEN", source::C_PATH_TOKEN);
}
fn group_199(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_0d5febe48b9c as source;
    let path = "packages/host/open-in-app/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_200(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_shared_dcfce0abdf7f as source;
    let path = "packages/host/open-in-app/src/shared.ts";
    put(out, path, "OPEN_IN_APP_APPS_PATH", source::C_OPEN_IN_APP_APPS_PATH);
    put(out, path, "OPEN_IN_APP_ICON_PREFIX_PATH", source::C_OPEN_IN_APP_ICON_PREFIX_PATH);
    put(out, path, "OPEN_IN_APP_OPEN_PATH", source::C_OPEN_IN_APP_OPEN_PATH);
}
fn group_201(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_6b4a5777e826 as source;
    let path = "packages/interaction/commands/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_202(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_27d72ffa8b1b as source;
    let path = "packages/interaction/permission-presets/src/index.ts";
    put(out, path, "CUSTOM_PRESET", source::C_CUSTOM_PRESET);
    put(out, path, "AUTO_PRESET", source::C_AUTO_PRESET);
}
fn group_203(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_186162e3a653 as source;
    let path = "packages/interaction/tool-ask-user/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_204(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_timed_0ee1c24e5f6c as source;
    let path = "packages/interaction/tool-ask-user/src/timed.ts";
    put(out, path, "skippedAnswerGuidance", source::C_skippedAnswerGuidance);
}
fn group_205(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_projection_70ffbbee7df6 as source;
    let path = "packages/interaction/user-questions/src/projection.ts";
    put(out, path, "ASK_USER_QUESTION_TOOL", source::C_ASK_USER_QUESTION_TOOL);
    put(out, path, "TIMED_WAIT_PARAMETER", source::C_TIMED_WAIT_PARAMETER);
}
fn group_206(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_5c78bec4c8a2 as source;
    let path = "packages/jobs/tool-jobs/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_207(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_8731aa9f2f01 as source;
    let path = "packages/llm/llm-deepseek-account/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_208(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_config_32f23aca552e as source;
    let path = "packages/llm/llm-deepseek/src/config.ts";
    put(out, path, "PUBLIC_BASE_URL", source::C_PUBLIC_BASE_URL);
}
fn group_209(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_file_store_cf0a5de631d8 as source;
    let path = "packages/llm/llm-deepseek/src/file-store.ts";
    put(out, path, "FILES_API_TIMEOUT", source::C_FILES_API_TIMEOUT);
}
fn group_210(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_files_api_76ffcac12d39 as source;
    let path = "packages/llm/llm-deepseek/src/files-api.ts";
    put(out, path, "MIN_FILE_EXPIRY_SECONDS", source::C_MIN_FILE_EXPIRY_SECONDS);
    put(out, path, "MAX_FILE_EXPIRY_SECONDS", source::C_MAX_FILE_EXPIRY_SECONDS);
    put(out, path, "MAX_FILE_UPLOAD_BYTES", source::C_MAX_FILE_UPLOAD_BYTES);
    put(out, path, "MAX_STORED_FILE_COUNT", source::C_MAX_STORED_FILE_COUNT);
    put(out, path, "MAX_STORED_FILE_BYTES", source::C_MAX_STORED_FILE_BYTES);
}
fn group_211(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_listing_config_347d0afdc454 as source;
    let path = "packages/llm/llm-deepseek/src/listing-config.ts";
    put(out, path, "DEFAULT_MODELS_TIMEOUT_MS", source::C_DEFAULT_MODELS_TIMEOUT_MS);
    put(out, path, "DEFAULT_MODELS_MAX_AGE_MS", source::C_DEFAULT_MODELS_MAX_AGE_MS);
}
fn group_212(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_listing_f9e2bc4fd4c8 as source;
    let path = "packages/llm/llm-deepseek/src/listing.ts";
    put(out, path, "MAX_BADGE_TEXT_LENGTH", source::C_MAX_BADGE_TEXT_LENGTH);
    put(out, path, "LISTING_TIMEOUT", source::C_LISTING_TIMEOUT);
}
fn group_213(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_auth_0a89a9a694e2 as source;
    let path = "packages/llm/llm-pi-ai/src/auth.ts";
    put(out, path, "RECORD_SCOPE", source::C_RECORD_SCOPE);
}
fn group_214(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_config_012904a447a2 as source;
    let path = "packages/llm/llm-pi-ai/src/config.ts";
    put(out, path, "DEFAULT_STREAM_IDLE_TIMEOUT_MS", source::C_DEFAULT_STREAM_IDLE_TIMEOUT_MS);
    put(out, path, "DEFAULT_MAX_REQUEST_IMAGE_BYTES", source::C_DEFAULT_MAX_REQUEST_IMAGE_BYTES);
    put(out, path, "DEFAULT_MAX_REQUEST_IMAGES", source::C_DEFAULT_MAX_REQUEST_IMAGES);
    put(out, path, "DEFAULT_IMAGE_OFFLOAD_COUNT_QUANTUM", source::C_DEFAULT_IMAGE_OFFLOAD_COUNT_QUANTUM);
    put(out, path, "DEFAULT_REQUEST_IMAGE_BUDGET_COUNT", source::C_DEFAULT_REQUEST_IMAGE_BUDGET_COUNT);
    put(out, path, "DEFAULT_REQUEST_IMAGE_PIXEL_BUDGET", source::C_DEFAULT_REQUEST_IMAGE_PIXEL_BUDGET);
    put(out, path, "DEFAULT_REQUEST_IMAGE_MAX_BYTES", source::C_DEFAULT_REQUEST_IMAGE_MAX_BYTES);
    put(out, path, "DEFAULT_CONTEXT_WINDOW", source::C_DEFAULT_CONTEXT_WINDOW);
    put(out, path, "DEFAULT_MAX_TOKENS", source::C_DEFAULT_MAX_TOKENS);
}
fn group_215(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_8f7f964959cc as source;
    let path = "packages/llm/llm-pi-ai/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_216(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_provider_row_8b7362744d3c as source;
    let path = "packages/llm/llm-pi-ai/src/provider-row.ts";
    put(out, path, "name", source::C_name);
}
fn group_217(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_estimate_3f732105bb32 as source;
    let path = "packages/llm/token-meter/src/estimate.ts";
    put(out, path, "ROLE_OVERHEAD", source::C_ROLE_OVERHEAD);
}
fn group_218(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_615f4f000313 as source;
    let path = "packages/lsp/lsp-stdio/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_219(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_a289db22e685 as source;
    let path = "packages/lsp/tool-lsp/src/index.ts";
    put(out, path, "name", source::C_name);
    put(out, path, "DEFAULT_LSP_TOOL_TIMEOUT_MS", source::C_DEFAULT_LSP_TOOL_TIMEOUT_MS);
    put(out, path, "LSP_PROMPT_TEXT", source::C_LSP_PROMPT_TEXT);
}
fn group_220(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_connection_dff794c9b25b as source;
    let path = "packages/mcp/mcp-client/src/connection.ts";
    put(out, path, "DEFAULT_MAX_INSTRUCTION_BYTES", source::C_DEFAULT_MAX_INSTRUCTION_BYTES);
}
fn group_221(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_500e3494b2aa as source;
    let path = "packages/mcp/mcp-client/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_222(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_tool_loading_98ebfc3508c5 as source;
    let path = "packages/mcp/mcp-client/src/tool-loading.ts";
    put(out, path, "LOADER_RAW_NAME", source::C_LOADER_RAW_NAME);
}
fn group_223(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_server_row_850ef1aeb203 as source;
    let path = "packages/mcp/mcp-manager/src/server-row.ts";
    put(out, path, "name", source::C_name);
}
fn group_224(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_7eb836c8522c as source;
    let path = "packages/plan/plan-mode/src/index.ts";
    put(out, path, "EXIT_PLAN_MODE", source::C_EXIT_PLAN_MODE);
}
fn group_225(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_9cdfe034800d as source;
    let path = "packages/preset/persona/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_226(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_scoped_repl_9615e0fb6dee as source;
    let path = "packages/ptc-runtime/ptc-runtime-node/src/evaluators/scoped-repl.ts";
    put(out, path, "RESERVED_PREFIX", source::C_RESERVED_PREFIX);
}
fn group_227(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_protocol_4db0e23dde4f as source;
    let path = "packages/ptc-runtime/ptc-runtime-node/src/protocol.ts";
    put(out, path, "PROGRAM_PROTOCOL_VERSION", source::C_PROGRAM_PROTOCOL_VERSION);
}
fn group_228(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_acl_skill_55f0c762970f as source;
    let path = "packages/sandbox/sandbox-windows-acl/src/acl-skill.ts";
    put(out, path, "ACL_DIAGNOSIS_SKILL", source::C_ACL_DIAGNOSIS_SKILL);
}
fn group_229(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_win32_abi_a37dcca0b526 as source;
    let path = "packages/sandbox/sandbox-windows-acl/src/win32-abi.ts";
    put(out, path, "PROCESS_QUERY_INFORMATION", source::C_PROCESS_QUERY_INFORMATION);
    put(out, path, "TOKEN_ASSIGN_PRIMARY", source::C_TOKEN_ASSIGN_PRIMARY);
    put(out, path, "TOKEN_DUPLICATE", source::C_TOKEN_DUPLICATE);
    put(out, path, "TOKEN_QUERY", source::C_TOKEN_QUERY);
    put(out, path, "TOKEN_ADJUST_DEFAULT", source::C_TOKEN_ADJUST_DEFAULT);
    put(out, path, "SE_GROUP_LOGON_ID", source::C_SE_GROUP_LOGON_ID);
    put(out, path, "STANDARD_RIGHTS_WRITE", source::C_STANDARD_RIGHTS_WRITE);
    put(out, path, "FILE_GENERIC_WRITE", source::C_FILE_GENERIC_WRITE);
    put(out, path, "DELETE", source::C_DELETE);
    put(out, path, "FILE_DELETE_CHILD", source::C_FILE_DELETE_CHILD);
    put(out, path, "GRANT_MASK", source::C_GRANT_MASK);
    put(out, path, "FILE_ALL_ACCESS", source::C_FILE_ALL_ACCESS);
    put(out, path, "DISABLE_MAX_PRIVILEGE", source::C_DISABLE_MAX_PRIVILEGE);
    put(out, path, "LUA_TOKEN", source::C_LUA_TOKEN);
    put(out, path, "WRITE_RESTRICTED", source::C_WRITE_RESTRICTED);
    put(out, path, "WinWorldSid", source::C_WinWorldSid);
    put(out, path, "TokenGroups", source::C_TokenGroups);
    put(out, path, "TokenDefaultDacl", source::C_TokenDefaultDacl);
    put(out, path, "DACL_SECURITY_INFORMATION", source::C_DACL_SECURITY_INFORMATION);
    put(out, path, "LABEL_SECURITY_INFORMATION", source::C_LABEL_SECURITY_INFORMATION);
    put(out, path, "SYSTEM_MANDATORY_LABEL_ACE_TYPE", source::C_SYSTEM_MANDATORY_LABEL_ACE_TYPE);
    put(out, path, "SYSTEM_MANDATORY_LABEL_NO_WRITE_UP", source::C_SYSTEM_MANDATORY_LABEL_NO_WRITE_UP);
    put(out, path, "TokenIntegrityLevel", source::C_TokenIntegrityLevel);
    put(out, path, "SE_GROUP_INTEGRITY", source::C_SE_GROUP_INTEGRITY);
    put(out, path, "WinLowLabelSid", source::C_WinLowLabelSid);
    put(out, path, "TOKEN_MANDATORY_LABEL_SIZE", source::C_TOKEN_MANDATORY_LABEL_SIZE);
    put(out, path, "ACL_HEADER_SIZE", source::C_ACL_HEADER_SIZE);
    put(out, path, "MANDATORY_ACE_OVERHEAD", source::C_MANDATORY_ACE_OVERHEAD);
    put(out, path, "ACL_REVISION", source::C_ACL_REVISION);
    put(out, path, "LPTR", source::C_LPTR);
    put(out, path, "SE_FILE_OBJECT", source::C_SE_FILE_OBJECT);
    put(out, path, "TRUSTEE_IS_UNKNOWN", source::C_TRUSTEE_IS_UNKNOWN);
    put(out, path, "TRUSTEE_IS_SID", source::C_TRUSTEE_IS_SID);
    put(out, path, "NO_MULTIPLE_TRUSTEE", source::C_NO_MULTIPLE_TRUSTEE);
    put(out, path, "GRANT_ACCESS", source::C_GRANT_ACCESS);
    put(out, path, "DENY_ACCESS", source::C_DENY_ACCESS);
    put(out, path, "REVOKE_ACCESS", source::C_REVOKE_ACCESS);
    put(out, path, "SUB_CONTAINERS_AND_OBJECTS_INHERIT", source::C_SUB_CONTAINERS_AND_OBJECTS_INHERIT);
    put(out, path, "CONTAINER_INHERIT_ACE", source::C_CONTAINER_INHERIT_ACE);
    put(out, path, "MAX_PATH", source::C_MAX_PATH);
    put(out, path, "ERROR_SUCCESS", source::C_ERROR_SUCCESS);
    put(out, path, "ERROR_LOCK_VIOLATION", source::C_ERROR_LOCK_VIOLATION);
    put(out, path, "GENERIC_READ", source::C_GENERIC_READ);
    put(out, path, "GENERIC_WRITE", source::C_GENERIC_WRITE);
    put(out, path, "FILE_SHARE_READ", source::C_FILE_SHARE_READ);
    put(out, path, "FILE_SHARE_WRITE", source::C_FILE_SHARE_WRITE);
    put(out, path, "FILE_SHARE_DELETE", source::C_FILE_SHARE_DELETE);
    put(out, path, "OPEN_ALWAYS", source::C_OPEN_ALWAYS);
    put(out, path, "LOCKFILE_EXCLUSIVE_LOCK", source::C_LOCKFILE_EXCLUSIVE_LOCK);
    put(out, path, "LOCKFILE_FAIL_IMMEDIATELY", source::C_LOCKFILE_FAIL_IMMEDIATELY);
    put(out, path, "ACCESS_ALLOWED_ACE_TYPE", source::C_ACCESS_ALLOWED_ACE_TYPE);
    put(out, path, "ACCESS_DENIED_ACE_TYPE", source::C_ACCESS_DENIED_ACE_TYPE);
    put(out, path, "SID_MAX_SUB_AUTHORITIES", source::C_SID_MAX_SUB_AUTHORITIES);
    put(out, path, "INHERITED_ACE", source::C_INHERITED_ACE);
    put(out, path, "SECURITY_MAX_SID_SIZE", source::C_SECURITY_MAX_SID_SIZE);
    put(out, path, "SID_AND_ATTRIBUTES_SIZE", source::C_SID_AND_ATTRIBUTES_SIZE);
    put(out, path, "TOKEN_GROUPS_OFFSET", source::C_TOKEN_GROUPS_OFFSET);
    put(out, path, "EXPLICIT_ACCESS_W_SIZE", source::C_EXPLICIT_ACCESS_W_SIZE);
    put(out, path, "TRUSTEE_W_OFFSET", source::C_TRUSTEE_W_OFFSET);
    put(out, path, "TRUSTEE_W_PTSTRNAME_OFFSET", source::C_TRUSTEE_W_PTSTRNAME_OFFSET);
}
fn group_230(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_445cce11aec6 as source;
    let path = "packages/sandbox/sandbox/src/index.ts";
    put(out, path, "SANDBOX_UNAVAILABLE", source::C_SANDBOX_UNAVAILABLE);
}
fn group_231(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_domain_451bc2d21071 as source;
    let path = "packages/schedule/schedule/src/domain.ts";
    put(out, path, "MIN_EVERY_INTERVAL_SECONDS", source::C_MIN_EVERY_INTERVAL_SECONDS);
    put(out, path, "MAX_TITLE_LENGTH", source::C_MAX_TITLE_LENGTH);
    put(out, path, "REQUIRED_TITLE_MESSAGE", source::C_REQUIRED_TITLE_MESSAGE);
}
fn group_232(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_time_source_dde61db91d08 as source;
    let path = "packages/schedule/schedule/src/time-source.ts";
    put(out, path, "MAX_TIMER_DELAY_MS", source::C_MAX_TIMER_DELAY_MS);
}
fn group_233(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_778939afb9f5 as source;
    let path = "packages/schedule/tool-schedule/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_234(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_launch_77fb538bea77 as source;
    let path = "packages/sdk/client/src/launch.ts";
    put(out, path, "DEFAULT_INITIALIZE_TIMEOUT_MS", source::C_DEFAULT_INITIALIZE_TIMEOUT_MS);
}
fn group_235(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_08edbf753073 as source;
    let path = "packages/sdk/server/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_236(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_ebb468aa5318 as source;
    let path = "packages/session-query/session-log-export/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_237(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_routes_0bb5bd75276c as source;
    let path = "packages/session-query/session-log-export/src/routes.ts";
    put(out, path, "SESSION_LOG_EXPORT_PATH", source::C_SESSION_LOG_EXPORT_PATH);
    put(out, path, "SESSION_MARKDOWN_EXPORT_PATH", source::C_SESSION_MARKDOWN_EXPORT_PATH);
}
fn group_238(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_bb684124678f as source;
    let path = "packages/session-query/session-query-sqlite/src/index.ts";
    put(out, path, "SESSION_QUERY_SQLITE_PATH_KEY", source::C_SESSION_QUERY_SQLITE_PATH_KEY);
    put(out, path, "SESSION_QUERY_SQLITE_DEFAULT_LIMIT", source::C_SESSION_QUERY_SQLITE_DEFAULT_LIMIT);
    put(out, path, "SESSION_QUERY_SQLITE_MAX_LIMIT", source::C_SESSION_QUERY_SQLITE_MAX_LIMIT);
    put(out, path, "SESSION_QUERY_SQLITE_SNIPPET_CHARS", source::C_SESSION_QUERY_SQLITE_SNIPPET_CHARS);
}
fn group_239(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_config_d269ecbeb651 as source;
    let path = "packages/session-query/session-query/src/config.ts";
    put(out, path, "SESSION_QUERY_READ_WINDOW_MAX", source::C_SESSION_QUERY_READ_WINDOW_MAX);
    put(out, path, "SESSION_QUERY_DEFAULT_PERSISTED_INSPECT_CONCURRENCY", source::C_SESSION_QUERY_DEFAULT_PERSISTED_INSPECT_CONCURRENCY);
    put(out, path, "SESSION_QUERY_DEFAULT_PREPARED_SESSION_CACHE_SIZE", source::C_SESSION_QUERY_DEFAULT_PREPARED_SESSION_CACHE_SIZE);
}
fn group_240(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_eefe002b1557 as source;
    let path = "packages/session-query/tool-session-list/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_241(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_list_6cdb3a00bf68 as source;
    let path = "packages/session-query/tool-session-list/src/list.ts";
    put(out, path, "DEFAULT_PAGE_LIMIT", source::C_DEFAULT_PAGE_LIMIT);
    put(out, path, "MAX_PAGE_LIMIT", source::C_MAX_PAGE_LIMIT);
}
fn group_242(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_f2f274891a07 as source;
    let path = "packages/session/session-checkpoint-policy/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_243(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_66febac0ccfb as source;
    let path = "packages/session/session-log-deepseek/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_244(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_d6a1b87bfffe as source;
    let path = "packages/session/session-stats/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_245(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_batch_8b10b48fd4f8 as source;
    let path = "packages/session/session-telemetry-otel/src/batch.ts";
    put(out, path, "DEFAULT_MAX_BATCH_EVENTS", source::C_DEFAULT_MAX_BATCH_EVENTS);
    put(out, path, "DEFAULT_MAX_BATCH_BYTES", source::C_DEFAULT_MAX_BATCH_BYTES);
    put(out, path, "DEFAULT_BATCH_DELAY_MILLIS", source::C_DEFAULT_BATCH_DELAY_MILLIS);
}
fn group_246(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_7008b81354f5 as source;
    let path = "packages/session/session-telemetry-otel/src/index.ts";
    put(out, path, "DEFAULT_SHUTDOWN_TIMEOUT_MILLIS", source::C_DEFAULT_SHUTDOWN_TIMEOUT_MILLIS);
}
fn group_247(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_0e353abc3c9f as source;
    let path = "packages/session/session-title-first-prompt-llm/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_248(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_9a73782f44c4 as source;
    let path = "packages/session/session-title-llm/src/index.ts";
    put(out, path, "SESSION_TITLE_TIMEOUT_CODE", source::C_SESSION_TITLE_TIMEOUT_CODE);
}
fn group_249(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_350d1ba13004 as source;
    let path = "packages/session/session-turn-outline/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_250(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_016eb8766d3a as source;
    let path = "packages/session/tool-session-control/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_251(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_85d6c2cd071a as source;
    let path = "packages/shell/pwsh-local/src/index.ts";
    put(out, path, "ENCODING_PREAMBLE", source::C_ENCODING_PREAMBLE);
}
fn group_252(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_ad63a649fa34 as source;
    let path = "packages/shell/shell-env/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_253(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_b7eaa2044877 as source;
    let path = "packages/shell/tool-bash/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_254(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_f6244cd2c458 as source;
    let path = "packages/skill/skill-filesystem/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_255(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_2b147c2c1be6 as source;
    let path = "packages/skill/skill-office/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_256(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_2be577f46e6c as source;
    let path = "packages/skill/tool-workspace-dependencies/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_257(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_store_664e46c10001 as source;
    let path = "packages/spill/spill-local/src/store.ts";
    put(out, path, "DEFAULT_ROOT_PREFIX", source::C_DEFAULT_ROOT_PREFIX);
}
fn group_258(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_7c29db615e86 as source;
    let path = "packages/spill/spill-policy/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_259(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_protocol_38d84a067340 as source;
    let path = "packages/ssh/ssh/src/protocol.ts";
    put(out, path, "SSH_PROTOCOL_VERSION", source::C_SSH_PROTOCOL_VERSION);
    put(out, path, "SSH_MAX_PROCESS_HANDLES", source::C_SSH_MAX_PROCESS_HANDLES);
    put(out, path, "SSH_MAX_TEXT_STREAMS", source::C_SSH_MAX_TEXT_STREAMS);
}
fn group_260(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_schemas_f2ba9f4fab05 as source;
    let path = "packages/ssh/ssh/src/schemas.ts";
    put(out, path, "MAX_BYTE_WRITE_BYTES", source::C_MAX_BYTE_WRITE_BYTES);
}
fn group_261(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_df1089a6a112 as source;
    let path = "packages/storage/storage-json/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_262(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_76832941bf55 as source;
    let path = "packages/subagent/subagent-acp/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_263(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_run_c42408f2c180 as source;
    let path = "packages/subagent/subagent-acp/src/run.ts";
    put(out, path, "DEFAULT_DISPOSE_EOF_GRACE_MS", source::C_DEFAULT_DISPOSE_EOF_GRACE_MS);
    put(out, path, "DEFAULT_DISPOSE_GRACE_MS", source::C_DEFAULT_DISPOSE_GRACE_MS);
}
fn group_264(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_595b85312b40 as source;
    let path = "packages/subagent/subagent-claude-code/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_265(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_b5cacec06a81 as source;
    let path = "packages/subagent/subagent-codex/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_266(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_run_7f625cc12b8e as source;
    let path = "packages/subagent/subagent-codex/src/run.ts";
    put(out, path, "DEFAULT_DISPOSE_GRACE_MS", source::C_DEFAULT_DISPOSE_GRACE_MS);
}
fn group_267(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_3fef170d88ad as source;
    let path = "packages/subagent/subagent-dsh-sdk/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_268(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_run_ab623a28c321 as source;
    let path = "packages/subagent/subagent-dsh-sdk/src/run.ts";
    put(out, path, "DEFAULT_DISPOSE_EOF_GRACE_MS", source::C_DEFAULT_DISPOSE_EOF_GRACE_MS);
    put(out, path, "DEFAULT_DISPOSE_GRACE_MS", source::C_DEFAULT_DISPOSE_GRACE_MS);
    put(out, path, "DEFAULT_SHUTDOWN_TIMEOUT_MS", source::C_DEFAULT_SHUTDOWN_TIMEOUT_MS);
}
fn group_269(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_8ff76a5c9979 as source;
    let path = "packages/subagent/subagent-fork-in-process/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_270(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_f9e5174835ee as source;
    let path = "packages/subagent/subagent-spawn-in-process/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_271(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_catalog_02d0bc4e44f7 as source;
    let path = "packages/subagent/subagent/src/catalog.ts";
    put(out, path, "SUBAGENT_CATALOG_VERSION", source::C_SUBAGENT_CATALOG_VERSION);
}
fn group_272(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_child_agent_c2b2a2393172 as source;
    let path = "packages/subagent/subagent/src/child-agent.ts";
    put(out, path, "SUBAGENT_DELEGATION_CONTEXT", source::C_SUBAGENT_DELEGATION_CONTEXT);
}
fn group_273(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_descriptor_007842c7c647 as source;
    let path = "packages/subagent/subagent/src/descriptor.ts";
    put(out, path, "SUBAGENT_DESCRIPTOR_VERSION", source::C_SUBAGENT_DESCRIPTOR_VERSION);
}
fn group_274(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_structured_6d699c2ff9ab as source;
    let path = "packages/subagent/subagent/src/structured.ts";
    put(out, path, "STRUCTURED_OUTPUT_TOOL", source::C_STRUCTURED_OUTPUT_TOOL);
}
fn group_275(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_bc34302d859b as source;
    let path = "packages/subagent/tool-subagent-control/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_276(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_159e8c42d05f as source;
    let path = "packages/subagent/tool-subagent/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_277(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_model_selection_settings_f8888e79e7a3 as source;
    let path = "packages/subagent/tool-subagent/src/model-selection-settings.ts";
    put(out, path, "name", source::C_name);
}
fn group_278(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_runner_launch_d8e909f7a3c7 as source;
    let path = "packages/subprocess/subprocess-local/src/runner-launch.ts";
    put(out, path, "SUBPROCESS_RUNNER_ENV", source::C_SUBPROCESS_RUNNER_ENV);
    put(out, path, "WINDOWS_RUNNER_SELECTION", source::C_WINDOWS_RUNNER_SELECTION);
}
fn group_279(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_control_dbd82ac44883 as source;
    let path = "packages/subprocess/subprocess/src/control.ts";
    put(out, path, "SUBPROCESS_CONTROL_FD", source::C_SUBPROCESS_CONTROL_FD);
    put(out, path, "SUBPROCESS_CONTROL_ENV", source::C_SUBPROCESS_CONTROL_ENV);
}
fn group_280(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_errors_da5039882d8f as source;
    let path = "packages/subprocess/win32-process/src/errors.ts";
    put(out, path, "WIN32_ERROR", source::C_WIN32_ERROR);
}
fn group_281(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_f8095493418e as source;
    let path = "packages/team/tool-agent-team/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_282(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_session_log_664a9db12b5e as source;
    let path = "packages/telemetry/otel/src/session-log.ts";
    put(out, path, "SESSION_LOG_MAX_REQUEST_BYTES", source::C_SESSION_LOG_MAX_REQUEST_BYTES);
}
fn group_283(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_config_8a83aada4901 as source;
    let path = "packages/terminal/terminal-bash/src/config.ts";
    put(out, path, "DEFAULT_BASH_SHELL", source::C_DEFAULT_BASH_SHELL);
}
fn group_284(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_bf06110be162 as source;
    let path = "packages/terminal/terminal-bash/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_285(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_modules_842c18456120 as source;
    let path = "packages/test-support/client-runtime/src/assembly/modules.ts";
    put(out, path, "MODULES_PACKAGE", source::C_MODULES_PACKAGE);
}
fn group_286(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_remote_proxies_f28121ab848d as source;
    let path = "packages/test-support/client-runtime/src/assembly/remote-proxies.ts";
    put(out, path, "REMOTES_PACKAGE", source::C_REMOTES_PACKAGE);
}
fn group_287(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_cli_d6191c1c6889 as source;
    let path = "packages/test-support/llm-mock-server/src/cli.ts";
    put(out, path, "CONNECTION_REFUSED_BEHAVIOR", source::C_CONNECTION_REFUSED_BEHAVIOR);
    put(out, path, "MOCK_LLM_CLI_USAGE", source::C_MOCK_LLM_CLI_USAGE);
}
fn group_288(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_7ceecac18026 as source;
    let path = "packages/test-support/llm-mock-server/src/index.ts";
    put(out, path, "MAX_MOCK_LLM_TIMER_DELAY_MS", source::C_MAX_MOCK_LLM_TIMER_DELAY_MS);
}
fn group_289(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_fb832be84ad7 as source;
    let path = "packages/test-support/llm-replay/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_290(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_d7de05a04d14 as source;
    let path = "packages/test-support/loader-smoke/src/index.ts";
    put(out, path, "LOADER_SMOKE_TEST_TIMEOUT_MS", source::C_LOADER_SMOKE_TEST_TIMEOUT_MS);
    put(out, path, "EXAMPLE_MODE_ENV", source::C_EXAMPLE_MODE_ENV);
}
fn group_291(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_workspace_91992f00ee37 as source;
    let path = "packages/test-support/session-snapshot/src/workspace.ts";
    put(out, path, "EMPTY_WORKSPACE_MARKER", source::C_EMPTY_WORKSPACE_MARKER);
}
fn group_292(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_96bc2bdac3e7 as source;
    let path = "packages/todo/tool-todo/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_293(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_reminder_f1b71b43fbf9 as source;
    let path = "packages/todo/tool-todo/src/reminder.ts";
    put(out, path, "TODO_WRITE_TOOL_NAME", source::C_TODO_WRITE_TOOL_NAME);
    put(out, path, "DEFAULT_REMINDER_INTERVAL_STEPS", source::C_DEFAULT_REMINDER_INTERVAL_STEPS);
    put(out, path, "DEFAULT_MAX_REMINDER_CHARS", source::C_DEFAULT_MAX_REMINDER_CHARS);
}
fn group_294(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_a3a582b65564 as source;
    let path = "packages/typert/loader/src/index.ts";
    put(out, path, "TYPERT_HOST_EXPORT", source::C_TYPERT_HOST_EXPORT);
    put(out, path, "name", source::C_name);
}
fn group_295(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_f86f1dd91fe3 as source;
    let path = "packages/util/plugin-market-index/src/index.ts";
    put(out, path, "MAX_INLINE_ICON_BYTES", source::C_MAX_INLINE_ICON_BYTES);
}
fn group_296(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_cron_c37fbd9f6693 as source;
    let path = "packages/util/time/src/cron.ts";
    put(out, path, "CRON_SEARCH_HORIZON_YEARS", source::C_CRON_SEARCH_HORIZON_YEARS);
}
fn group_297(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_50088bb7af31 as source;
    let path = "packages/util/timeout/src/index.ts";
    put(out, path, "MAX_TIMER_DELAY_MS", source::C_MAX_TIMER_DELAY_MS);
}
fn group_298(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_ad2c87779438 as source;
    let path = "packages/web/tool-web/src/index.ts";
    put(out, path, "name", source::C_name);
    put(out, path, "DEFAULT_WEB_TOOL_TIMEOUT_MS", source::C_DEFAULT_WEB_TOOL_TIMEOUT_MS);
    put(out, path, "DEFAULT_FETCH_MAX_OUTPUT_CHARS", source::C_DEFAULT_FETCH_MAX_OUTPUT_CHARS);
}
fn group_299(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_search_db37f924b981 as source;
    let path = "packages/web/tool-web/src/search.ts";
    put(out, path, "WEB_SEARCH_MAX_RESULTS", source::C_WEB_SEARCH_MAX_RESULTS);
    put(out, path, "WEB_SEARCH_MAX_QUERIES", source::C_WEB_SEARCH_MAX_QUERIES);
    put(out, path, "WEB_SEARCH_SUMMARY_MAX_CHARS", source::C_WEB_SEARCH_SUMMARY_MAX_CHARS);
}
fn group_300(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_fetch_d118465433b9 as source;
    let path = "packages/web/web-deepseek-api/src/fetch.ts";
    put(out, path, "DEEPSEEK_FETCH_API_PROVIDER_ID", source::C_DEEPSEEK_FETCH_API_PROVIDER_ID);
}
fn group_301(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_80906a49cb64 as source;
    let path = "packages/web/web-deepseek-api/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn group_302(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_b9a73889cf66 as source;
    let path = "packages/web/web-fetch-http/src/index.ts";
    put(out, path, "DEFAULT_USER_AGENT", source::C_DEFAULT_USER_AGENT);
    put(out, path, "name", source::C_name);
}
fn group_303(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_policy_a6593ce182d3 as source;
    let path = "packages/web/web-fetch-http/src/policy.ts";
    put(out, path, "WEB_FETCH_MAX_URL_LENGTH", source::C_WEB_FETCH_MAX_URL_LENGTH);
}
fn group_304(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_e9c3b90286a2 as source;
    let path = "packages/web/web-search-deepseek/src/index.ts";
    put(out, path, "name", source::C_name);
    put(out, path, "WEB_SEARCH_DEEPSEEK_SETTINGS_NAMESPACE", source::C_WEB_SEARCH_DEEPSEEK_SETTINGS_NAMESPACE);
}
fn group_305(out: &mut Vec<Value>) {
    use ported_runtime::scalar_declarations::r#port_index_36575ab1de1e as source;
    let path = "packages/workflow/tool-workflow/src/index.ts";
    put(out, path, "name", source::C_name);
}
fn main() {
    let mut out: Vec<Value> = Vec::new();
    group_0(&mut out);
    group_1(&mut out);
    group_2(&mut out);
    group_3(&mut out);
    group_4(&mut out);
    group_5(&mut out);
    group_6(&mut out);
    group_7(&mut out);
    group_8(&mut out);
    group_9(&mut out);
    group_10(&mut out);
    group_11(&mut out);
    group_12(&mut out);
    group_13(&mut out);
    group_14(&mut out);
    group_15(&mut out);
    group_16(&mut out);
    group_17(&mut out);
    group_18(&mut out);
    group_19(&mut out);
    group_20(&mut out);
    group_21(&mut out);
    group_22(&mut out);
    group_23(&mut out);
    group_24(&mut out);
    group_25(&mut out);
    group_26(&mut out);
    group_27(&mut out);
    group_28(&mut out);
    group_29(&mut out);
    group_30(&mut out);
    group_31(&mut out);
    group_32(&mut out);
    group_33(&mut out);
    group_34(&mut out);
    group_35(&mut out);
    group_36(&mut out);
    group_37(&mut out);
    group_38(&mut out);
    group_39(&mut out);
    group_40(&mut out);
    group_41(&mut out);
    group_42(&mut out);
    group_43(&mut out);
    group_44(&mut out);
    group_45(&mut out);
    group_46(&mut out);
    group_47(&mut out);
    group_48(&mut out);
    group_49(&mut out);
    group_50(&mut out);
    group_51(&mut out);
    group_52(&mut out);
    group_53(&mut out);
    group_54(&mut out);
    group_55(&mut out);
    group_56(&mut out);
    group_57(&mut out);
    group_58(&mut out);
    group_59(&mut out);
    group_60(&mut out);
    group_61(&mut out);
    group_62(&mut out);
    group_63(&mut out);
    group_64(&mut out);
    group_65(&mut out);
    group_66(&mut out);
    group_67(&mut out);
    group_68(&mut out);
    group_69(&mut out);
    group_70(&mut out);
    group_71(&mut out);
    group_72(&mut out);
    group_73(&mut out);
    group_74(&mut out);
    group_75(&mut out);
    group_76(&mut out);
    group_77(&mut out);
    group_78(&mut out);
    group_79(&mut out);
    group_80(&mut out);
    group_81(&mut out);
    group_82(&mut out);
    group_83(&mut out);
    group_84(&mut out);
    group_85(&mut out);
    group_86(&mut out);
    group_87(&mut out);
    group_88(&mut out);
    group_89(&mut out);
    group_90(&mut out);
    group_91(&mut out);
    group_92(&mut out);
    group_93(&mut out);
    group_94(&mut out);
    group_95(&mut out);
    group_96(&mut out);
    group_97(&mut out);
    group_98(&mut out);
    group_99(&mut out);
    group_100(&mut out);
    group_101(&mut out);
    group_102(&mut out);
    group_103(&mut out);
    group_104(&mut out);
    group_105(&mut out);
    group_106(&mut out);
    group_107(&mut out);
    group_108(&mut out);
    group_109(&mut out);
    group_110(&mut out);
    group_111(&mut out);
    group_112(&mut out);
    group_113(&mut out);
    group_114(&mut out);
    group_115(&mut out);
    group_116(&mut out);
    group_117(&mut out);
    group_118(&mut out);
    group_119(&mut out);
    group_120(&mut out);
    group_121(&mut out);
    group_122(&mut out);
    group_123(&mut out);
    group_124(&mut out);
    group_125(&mut out);
    group_126(&mut out);
    group_127(&mut out);
    group_128(&mut out);
    group_129(&mut out);
    group_130(&mut out);
    group_131(&mut out);
    group_132(&mut out);
    group_133(&mut out);
    group_134(&mut out);
    group_135(&mut out);
    group_136(&mut out);
    group_137(&mut out);
    group_138(&mut out);
    group_139(&mut out);
    group_140(&mut out);
    group_141(&mut out);
    group_142(&mut out);
    group_143(&mut out);
    group_144(&mut out);
    group_145(&mut out);
    group_146(&mut out);
    group_147(&mut out);
    group_148(&mut out);
    group_149(&mut out);
    group_150(&mut out);
    group_151(&mut out);
    group_152(&mut out);
    group_153(&mut out);
    group_154(&mut out);
    group_155(&mut out);
    group_156(&mut out);
    group_157(&mut out);
    group_158(&mut out);
    group_159(&mut out);
    group_160(&mut out);
    group_161(&mut out);
    group_162(&mut out);
    group_163(&mut out);
    group_164(&mut out);
    group_165(&mut out);
    group_166(&mut out);
    group_167(&mut out);
    group_168(&mut out);
    group_169(&mut out);
    group_170(&mut out);
    group_171(&mut out);
    group_172(&mut out);
    group_173(&mut out);
    group_174(&mut out);
    group_175(&mut out);
    group_176(&mut out);
    group_177(&mut out);
    group_178(&mut out);
    group_179(&mut out);
    group_180(&mut out);
    group_181(&mut out);
    group_182(&mut out);
    group_183(&mut out);
    group_184(&mut out);
    group_185(&mut out);
    group_186(&mut out);
    group_187(&mut out);
    group_188(&mut out);
    group_189(&mut out);
    group_190(&mut out);
    group_191(&mut out);
    group_192(&mut out);
    group_193(&mut out);
    group_194(&mut out);
    group_195(&mut out);
    group_196(&mut out);
    group_197(&mut out);
    group_198(&mut out);
    group_199(&mut out);
    group_200(&mut out);
    group_201(&mut out);
    group_202(&mut out);
    group_203(&mut out);
    group_204(&mut out);
    group_205(&mut out);
    group_206(&mut out);
    group_207(&mut out);
    group_208(&mut out);
    group_209(&mut out);
    group_210(&mut out);
    group_211(&mut out);
    group_212(&mut out);
    group_213(&mut out);
    group_214(&mut out);
    group_215(&mut out);
    group_216(&mut out);
    group_217(&mut out);
    group_218(&mut out);
    group_219(&mut out);
    group_220(&mut out);
    group_221(&mut out);
    group_222(&mut out);
    group_223(&mut out);
    group_224(&mut out);
    group_225(&mut out);
    group_226(&mut out);
    group_227(&mut out);
    group_228(&mut out);
    group_229(&mut out);
    group_230(&mut out);
    group_231(&mut out);
    group_232(&mut out);
    group_233(&mut out);
    group_234(&mut out);
    group_235(&mut out);
    group_236(&mut out);
    group_237(&mut out);
    group_238(&mut out);
    group_239(&mut out);
    group_240(&mut out);
    group_241(&mut out);
    group_242(&mut out);
    group_243(&mut out);
    group_244(&mut out);
    group_245(&mut out);
    group_246(&mut out);
    group_247(&mut out);
    group_248(&mut out);
    group_249(&mut out);
    group_250(&mut out);
    group_251(&mut out);
    group_252(&mut out);
    group_253(&mut out);
    group_254(&mut out);
    group_255(&mut out);
    group_256(&mut out);
    group_257(&mut out);
    group_258(&mut out);
    group_259(&mut out);
    group_260(&mut out);
    group_261(&mut out);
    group_262(&mut out);
    group_263(&mut out);
    group_264(&mut out);
    group_265(&mut out);
    group_266(&mut out);
    group_267(&mut out);
    group_268(&mut out);
    group_269(&mut out);
    group_270(&mut out);
    group_271(&mut out);
    group_272(&mut out);
    group_273(&mut out);
    group_274(&mut out);
    group_275(&mut out);
    group_276(&mut out);
    group_277(&mut out);
    group_278(&mut out);
    group_279(&mut out);
    group_280(&mut out);
    group_281(&mut out);
    group_282(&mut out);
    group_283(&mut out);
    group_284(&mut out);
    group_285(&mut out);
    group_286(&mut out);
    group_287(&mut out);
    group_288(&mut out);
    group_289(&mut out);
    group_290(&mut out);
    group_291(&mut out);
    group_292(&mut out);
    group_293(&mut out);
    group_294(&mut out);
    group_295(&mut out);
    group_296(&mut out);
    group_297(&mut out);
    group_298(&mut out);
    group_299(&mut out);
    group_300(&mut out);
    group_301(&mut out);
    group_302(&mut out);
    group_303(&mut out);
    group_304(&mut out);
    group_305(&mut out);
    println!("{}", Value::Array(out));
}
