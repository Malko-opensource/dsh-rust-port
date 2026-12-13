mod port_host_protocol_62180450ceaf;
mod port_platform_ipc_e21c4f7aaf68;
mod port_windows_layout_0579a2a4ac28;
mod port_locales_9b910003c574;
mod port_styles_aa31ba12728c;
mod port_login_locales_4c13e7da1a03;
mod port_locales_2f3ea78d23ad;
mod port_locales_b0bcd485f79f;
mod port_locales_3bd9ebb596c9;
mod port_locales_df32e535660a;
mod port_locales_9325be60dd98;
mod port_locales_f98ad73f1f4c;
mod port_locales_a828635e5955;
mod port_render_limits_dd0c833d985a;
mod port_ax_limits_a5b4090048e0;
mod port_system_input_locales_6de3cbfe5487;
mod port_network_a8f0549f91e4;
mod port_version_a0c9c7a21c32;
mod port_viewer_states_b915343e8d2d;
mod port_read_budgets_a916e6098230;
mod port_defaults_c7aa9a962e78;
mod port_rules_aa4bcfef09e5;
mod port_image_layout_3c8123f62517;
mod port_module_proxies_9c32f5c82bd0;
mod port_replaced_externals_486d2ae0d0dc;
mod port_ripgrep_8aaf4aa71c50;
mod port_directory_8082cfbcd31b;
mod port_internals_ca562b0d0a34;
mod port_defaults_50338c1fbdf4;
mod port_models_aea2982755a2;
mod port_provider_data_14c73bd1f36d;
mod port_record_format_dea727220e58;
mod port_types_f5a9ad9efdcf;
mod port_abi_f071049e01f0;
mod port_catalog_eb505475d701;
pub fn lookup(path: &str) -> Option<(&'static str, crate::data_values::Declarations, &'static [&'static str])> {
    match path {
        "apps/desktop/src/host-protocol.ts" => Some(("apps/desktop/src/host-protocol.ts", port_host_protocol_62180450ceaf::DECLARATIONS, &[])),
        "apps/desktop/src/platform-ipc.ts" => Some(("apps/desktop/src/platform-ipc.ts", port_platform_ipc_e21c4f7aaf68::DECLARATIONS, &[])),
        "apps/desktop/src/windows-layout.ts" => Some(("apps/desktop/src/windows-layout.ts", port_windows_layout_0579a2a4ac28::DECLARATIONS, &[])),
        "packages/client/remote-connection/src/anonymous/locales.ts" => Some(("packages/client/remote-connection/src/anonymous/locales.ts", port_locales_9b910003c574::DECLARATIONS, &[])),
        "packages/client/remote-connection/src/anonymous/styles.ts" => Some(("packages/client/remote-connection/src/anonymous/styles.ts", port_styles_aa31ba12728c::DECLARATIONS, &[])),
        "packages/client/remote-connection/src/login-locales.ts" => Some(("packages/client/remote-connection/src/login-locales.ts", port_login_locales_4c13e7da1a03::DECLARATIONS, &[])),
        "packages/connector/dingtalk/src/locales.ts" => Some(("packages/connector/dingtalk/src/locales.ts", port_locales_2f3ea78d23ad::DECLARATIONS, &[])),
        "packages/connector/feishu/src/locales.ts" => Some(("packages/connector/feishu/src/locales.ts", port_locales_b0bcd485f79f::DECLARATIONS, &[])),
        "packages/connector/linear/src/locales.ts" => Some(("packages/connector/linear/src/locales.ts", port_locales_3bd9ebb596c9::DECLARATIONS, &[])),
        "packages/connector/notion/src/locales.ts" => Some(("packages/connector/notion/src/locales.ts", port_locales_df32e535660a::DECLARATIONS, &[])),
        "packages/connector/tencent-docs/src/locales.ts" => Some(("packages/connector/tencent-docs/src/locales.ts", port_locales_9325be60dd98::DECLARATIONS, &[])),
        "packages/connector/tencent-meeting/src/locales.ts" => Some(("packages/connector/tencent-meeting/src/locales.ts", port_locales_f98ad73f1f4c::DECLARATIONS, &[])),
        "packages/connector/wecom/src/locales.ts" => Some(("packages/connector/wecom/src/locales.ts", port_locales_a828635e5955::DECLARATIONS, &[])),
        "packages/experimental/client-ui-office-frame-forwarding/src/render-limits.ts" => Some(("packages/experimental/client-ui-office-frame-forwarding/src/render-limits.ts", port_render_limits_dd0c833d985a::DECLARATIONS, &[])),
        "packages/experimental/cua-macos/src/ax-limits.ts" => Some(("packages/experimental/cua-macos/src/ax-limits.ts", port_ax_limits_a5b4090048e0::DECLARATIONS, &[])),
        "packages/experimental/cua/src/system-input-locales.ts" => Some(("packages/experimental/cua/src/system-input-locales.ts", port_system_input_locales_6de3cbfe5487::DECLARATIONS, &[])),
        "packages/experimental/inspector/src/shared/bridge/messages/network.ts" => Some(("packages/experimental/inspector/src/shared/bridge/messages/network.ts", port_network_a8f0549f91e4::DECLARATIONS, &[])),
        "packages/experimental/inspector/src/shared/bridge/version.ts" => Some(("packages/experimental/inspector/src/shared/bridge/version.ts", port_version_a0c9c7a21c32::DECLARATIONS, &[])),
        "packages/experimental/liveshare-protocol/src/viewer-states.ts" => Some(("packages/experimental/liveshare-protocol/src/viewer-states.ts", port_viewer_states_b915343e8d2d::DECLARATIONS, &[])),
        "packages/experimental/liveshare/src/read-budgets.ts" => Some(("packages/experimental/liveshare/src/read-budgets.ts", port_read_budgets_a916e6098230::DECLARATIONS, &[])),
        "packages/experimental/timeline/src/defaults.ts" => Some(("packages/experimental/timeline/src/defaults.ts", port_defaults_c7aa9a962e78::DECLARATIONS, &[])),
        "packages/experimental/webworker-packer/src/rules.ts" => Some(("packages/experimental/webworker-packer/src/rules.ts", port_rules_aa4bcfef09e5::DECLARATIONS, &[])),
        "packages/experimental/webworker-runtime/src/image-layout.ts" => Some(("packages/experimental/webworker-runtime/src/image-layout.ts", port_image_layout_3c8123f62517::DECLARATIONS, &[])),
        "packages/experimental/webworker-runtime/src/module-proxies.ts" => Some(("packages/experimental/webworker-runtime/src/module-proxies.ts", port_module_proxies_9c32f5c82bd0::DECLARATIONS, &[])),
        "packages/experimental/webworker-runtime/src/node/external_packages/replaced-externals.ts" => Some(("packages/experimental/webworker-runtime/src/node/external_packages/replaced-externals.ts", port_replaced_externals_486d2ae0d0dc::DECLARATIONS, &[])),
        "packages/experimental/webworker-runtime/src/node/external_packages/ripgrep.ts" => Some(("packages/experimental/webworker-runtime/src/node/external_packages/ripgrep.ts", port_ripgrep_8aaf4aa71c50::DECLARATIONS, &[])),
        "packages/experimental/worktree/src/directory.ts" => Some(("packages/experimental/worktree/src/directory.ts", port_directory_8082cfbcd31b::DECLARATIONS, &[])),
        "packages/host/open-in-app/src/internals.ts" => Some(("packages/host/open-in-app/src/internals.ts", port_internals_ca562b0d0a34::DECLARATIONS, &[])),
        "packages/llm/llm-deepseek/src/defaults.ts" => Some(("packages/llm/llm-deepseek/src/defaults.ts", port_defaults_50338c1fbdf4::DECLARATIONS, &[])),
        "packages/llm/llm-deepseek/src/models.ts" => Some(("packages/llm/llm-deepseek/src/models.ts", port_models_aea2982755a2::DECLARATIONS, &[])),
        "packages/llm/llm-pi-ai/src/provider-data.generated.ts" => Some(("packages/llm/llm-pi-ai/src/provider-data.generated.ts", port_provider_data_14c73bd1f36d::DECLARATIONS, &[])),
        "packages/session/session-telemetry-otel/src/record-format.ts" => Some(("packages/session/session-telemetry-otel/src/record-format.ts", port_record_format_dea727220e58::DECLARATIONS, &[])),
        "packages/subprocess/subprocess/src/types.ts" => Some(("packages/subprocess/subprocess/src/types.ts", port_types_f5a9ad9efdcf::DECLARATIONS, &[])),
        "packages/subprocess/win32-process/src/abi.ts" => Some(("packages/subprocess/win32-process/src/abi.ts", port_abi_f071049e01f0::DECLARATIONS, &[])),
        "packages/util/official-bundles/src/catalog.generated.ts" => Some(("packages/util/official-bundles/src/catalog.generated.ts", port_catalog_eb505475d701::DECLARATIONS, &[])),
        "packages/client/file-upload/src/protocol.ts" => Some(("packages/client/file-upload/src/protocol.ts", crate::data_closures::port_protocol_9b18106d5d5a::DECLARATIONS, &[])),
        "packages/experimental/cua/src/locales.ts" => Some(("packages/experimental/cua/src/locales.ts", crate::data_closures::port_locales_88604e8cdbdc::DECLARATIONS, &[])),
        "packages/experimental/deepseek-chat-import/src/protocol.ts" => Some(("packages/experimental/deepseek-chat-import/src/protocol.ts", crate::data_closures::port_protocol_7c0fddc66c66::DECLARATIONS, &[])),
        "packages/experimental/im/src/schema.ts" => Some(("packages/experimental/im/src/schema.ts", crate::data_closures::port_schema_d7917c3d8d13::DECLARATIONS, &[])),
        "packages/experimental/webworker-runtime/src/storage/paths.ts" => Some(("packages/experimental/webworker-runtime/src/storage/paths.ts", crate::data_closures::port_paths_dd46e22dd433::DECLARATIONS, &[])),
        "packages/host/open-in-app/src/shared.ts" => Some(("packages/host/open-in-app/src/shared.ts", crate::data_closures::port_shared_dcfce0abdf7f::DECLARATIONS, &[])),
        "packages/session-query/session-log-export/src/routes.ts" => Some(("packages/session-query/session-log-export/src/routes.ts", crate::data_closures::port_routes_0bb5bd75276c::DECLARATIONS, &[])),
        _ => None,
    }
}
