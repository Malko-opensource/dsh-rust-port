// Generated from the complete host entry bodies.
#[derive(Clone, Copy)]
pub enum HostFace { Plugin(fn()), Namespace }
pub fn lookup(specifier: &str) -> Option<HostFace> {
    match specifier {
        "@deepseek-ai/dsh-base" => Some(HostFace::Namespace),
        "@deepseek-ai/dsh-sdk-minimal" => Some(HostFace::Namespace),
        "@deepseek-ai/dsh-client-resources" => Some(HostFace::Plugin(port_index_50cfa593c970::apply)),
        "@deepseek-ai/dsh-client-script-realm-iframe" => Some(HostFace::Plugin(port_index_3c18c4db4741::apply)),
        "@deepseek-ai/dsh-client-script-realm" => Some(HostFace::Plugin(port_index_058668d214ad::apply)),
        "@deepseek-ai/dsh-client-ui-action-cards" => Some(HostFace::Plugin(port_index_fd8ae4215bf0::apply)),
        "@deepseek-ai/dsh-client-ui-agent-preset" => Some(HostFace::Plugin(port_index_bbcd2fa46c52::apply)),
        "@deepseek-ai/dsh-client-ui-agent-team" => Some(HostFace::Plugin(port_index_1fc1652ea677::apply)),
        "@deepseek-ai/dsh-client-ui-approval" => Some(HostFace::Plugin(port_index_67b0a4ba1a47::apply)),
        "@deepseek-ai/dsh-client-ui-attachment" => Some(HostFace::Plugin(port_index_41875f69ce69::apply)),
        "@deepseek-ai/dsh-client-ui-brand-official" => Some(HostFace::Plugin(port_index_6fae97aa0ad9::apply)),
        "@deepseek-ai/dsh-client-ui-commands" => Some(HostFace::Plugin(port_index_c2c8a4cd9c0e::apply)),
        "@deepseek-ai/dsh-client-ui-creation-recommendations" => Some(HostFace::Plugin(port_index_08ec43ea272c::apply)),
        "@deepseek-ai/dsh-client-ui-directory-picker-browse" => Some(HostFace::Plugin(port_index_c97c091f77b6::apply)),
        "@deepseek-ai/dsh-client-ui-directory-picker-native" => Some(HostFace::Plugin(port_index_b3fbfdbabc4a::apply)),
        "@deepseek-ai/dsh-client-ui-dockkit" => Some(HostFace::Plugin(port_index_8b7299f80a7d::apply)),
        "@deepseek-ai/dsh-client-ui-entry-customization" => Some(HostFace::Plugin(port_index_7975f954095f::apply)),
        "@deepseek-ai/dsh-client-ui-file-actions" => Some(HostFace::Plugin(port_index_47dde33c0372::apply)),
        "@deepseek-ai/dsh-client-ui-file-drag" => Some(HostFace::Plugin(port_index_370fcad03dc0::apply)),
        "@deepseek-ai/dsh-client-ui-goal" => Some(HostFace::Plugin(port_index_63edd70eac0c::apply)),
        "@deepseek-ai/dsh-client-ui-input-trigger" => Some(HostFace::Plugin(port_index_e9e5925c2d01::apply)),
        "@deepseek-ai/dsh-client-ui-jobs" => Some(HostFace::Plugin(port_index_406bfe38c965::apply)),
        "@deepseek-ai/dsh-client-ui-layout" => Some(HostFace::Plugin(port_index_be81d2565798::apply)),
        "@deepseek-ai/dsh-client-ui-message-feedback" => Some(HostFace::Plugin(port_index_589d181dc6b4::apply)),
        "@deepseek-ai/dsh-client-ui-model-selection" => Some(HostFace::Plugin(port_index_47b6155559ff::apply)),
        "@deepseek-ai/dsh-client-ui-open-in-app" => Some(HostFace::Plugin(port_index_99132de8cdbc::apply)),
        "@deepseek-ai/dsh-client-ui-permission-presets" => Some(HostFace::Plugin(port_index_abc260d9e761::apply)),
        "@deepseek-ai/dsh-client-ui-plan" => Some(HostFace::Plugin(port_index_3f284fa223b7::apply)),
        "@deepseek-ai/dsh-client-ui-plugin-market" => Some(HostFace::Plugin(port_index_c84914e529ec::apply)),
        "@deepseek-ai/dsh-client-ui-plugin-recommendations" => Some(HostFace::Plugin(port_index_8604c38b2953::apply)),
        "@deepseek-ai/dsh-client-ui-primitives" => Some(HostFace::Plugin(port_index_e16fdb1b9b47::apply)),
        "@deepseek-ai/dsh-client-ui-reference" => Some(HostFace::Plugin(port_index_7bf52b1f75c1::apply)),
        "@deepseek-ai/dsh-client-ui-renderer" => Some(HostFace::Plugin(port_index_1e851f84ab18::apply)),
        "@deepseek-ai/dsh-client-ui-responsive" => Some(HostFace::Plugin(port_index_11bbe2d1196e::apply)),
        "@deepseek-ai/dsh-client-ui-schedule" => Some(HostFace::Plugin(port_index_94aa409e4eae::apply)),
        "@deepseek-ai/dsh-client-ui-secret-mask" => Some(HostFace::Plugin(port_index_cfb50cccc57e::apply)),
        "@deepseek-ai/dsh-client-ui-session-panel" => Some(HostFace::Plugin(port_index_8265f3b69f0b::apply)),
        "@deepseek-ai/dsh-client-ui-session" => Some(HostFace::Plugin(port_index_ef4e656fdc02::apply)),
        "@deepseek-ai/dsh-client-ui-settings-agent-loop" => Some(HostFace::Plugin(port_index_70233f65a8dd::apply)),
        "@deepseek-ai/dsh-client-ui-settings-session-log" => Some(HostFace::Plugin(port_index_73a242005563::apply)),
        "@deepseek-ai/dsh-client-ui-settings-shell" => Some(HostFace::Plugin(port_index_03e4a4aedd8d::apply)),
        "@deepseek-ai/dsh-client-ui-settings-subagent" => Some(HostFace::Plugin(port_index_0342ba4e5357::apply)),
        "@deepseek-ai/dsh-client-ui-settings-web-search" => Some(HostFace::Plugin(port_index_6b6bafe1e8ee::apply)),
        "@deepseek-ai/dsh-client-ui-shortcuts" => Some(HostFace::Plugin(port_index_80796f0459e4::apply)),
        "@deepseek-ai/dsh-client-ui-sidebar-browser" => Some(HostFace::Plugin(port_index_c46f74ede7bf::apply)),
        "@deepseek-ai/dsh-client-ui-sidebar-files" => Some(HostFace::Plugin(port_index_62442cd85295::apply)),
        "@deepseek-ai/dsh-client-ui-sidebar-right" => Some(HostFace::Plugin(port_index_cdd72e9993eb::apply)),
        "@deepseek-ai/dsh-client-ui-sidebar-terminal" => Some(HostFace::Plugin(port_index_e7713b83c54a::apply)),
        "@deepseek-ai/dsh-client-ui-sidebar" => Some(HostFace::Plugin(port_index_1dacb5752bcb::apply)),
        "@deepseek-ai/dsh-client-ui-skill" => Some(HostFace::Plugin(port_index_73a35b170c1a::apply)),
        "@deepseek-ai/dsh-client-ui-slots" => Some(HostFace::Plugin(port_index_7432810462b5::apply)),
        "@deepseek-ai/dsh-client-ui-subagent" => Some(HostFace::Plugin(port_index_b4e93a890fbb::apply)),
        "@deepseek-ai/dsh-client-ui-tool" => Some(HostFace::Plugin(port_index_fd20ec5f6437::apply)),
        "@deepseek-ai/dsh-client-ui-user-questions" => Some(HostFace::Plugin(port_index_dbb60881f36f::apply)),
        "@deepseek-ai/dsh-client-ui-workflow-run" => Some(HostFace::Plugin(port_index_17b98878221e::apply)),
        "@deepseek-ai/dsh-experimental-badge-skill-bundle" => Some(HostFace::Namespace),
        "@deepseek-ai/dsh-experimental-client-ui-claude-code-mods" => Some(HostFace::Plugin(port_index_d83b3759f820::apply)),
        "@deepseek-ai/dsh-client-ui-read-aloud" => Some(HostFace::Plugin(port_index_65920657c88b::apply)),
        "@deepseek-ai/dsh-client-ui-sidechat" => Some(HostFace::Plugin(port_index_0cdc64368c69::apply)),
        "@deepseek-ai/dsh-experimental-client-ui-stats" => Some(HostFace::Plugin(port_index_3a32d9871e6d::apply)),
        "@deepseek-ai/dsh-experimental-client-ui-voice-input" => Some(HostFace::Plugin(port_index_b141e92dd8c1::apply)),
        "@deepseek-ai/dsh-experimental-cot-translation-bundle" => Some(HostFace::Namespace),
        "@deepseek-ai/dsh-cua-bundle" => Some(HostFace::Namespace),
        "@deepseek-ai/dsh-experimental-forge-bundle" => Some(HostFace::Namespace),
        "@deepseek-ai/dsh-im-bundle" => Some(HostFace::Namespace),
        "@deepseek-ai/dsh-experimental-inspector-profile" => Some(HostFace::Namespace),
        "@deepseek-ai/dsh-office-frame-forwarding-bundle" => Some(HostFace::Namespace),
        "@deepseek-ai/dsh-experimental-plugin-market-bundle" => Some(HostFace::Namespace),
        "@deepseek-ai/dsh-experimental-ralph-bundle" => Some(HostFace::Namespace),
        "@deepseek-ai/dsh-read-aloud-bundle" => Some(HostFace::Namespace),
        "@deepseek-ai/dsh-experimental-session-inspector" => Some(HostFace::Plugin(port_index_f2777548178b::apply)),
        "@deepseek-ai/dsh-experimental-session-search" => Some(HostFace::Namespace),
        "@deepseek-ai/dsh-experimental-session-titles-bundle" => Some(HostFace::Namespace),
        "@deepseek-ai/dsh-experimental-terminal-bundle" => Some(HostFace::Namespace),
        "@deepseek-ai/dsh-experimental-voice-input-bundle" => Some(HostFace::Namespace),
        "@deepseek-ai/dsh-cordis-client-runner" => Some(HostFace::Plugin(port_index_f5e933d03c1c::apply)),
        "@deepseek-ai/dsh-client-ui-cordis" => Some(HostFace::Plugin(port_index_73121531bba2::apply)),
        "@deepseek-ai/dsh-message-quotes" => Some(HostFace::Plugin(port_index_d83057ffe067::apply)),
        "@deepseek-ai/dsh-client-config" => Some(HostFace::Plugin(port_index_8d26ec5f3494::apply)),
        "@deepseek-ai/dsh-package-manifest" => Some(HostFace::Namespace),
        _ => None,
    }
}
mod port_index_50cfa593c970 { pub(super) fn apply() {} }
mod port_index_3c18c4db4741 { pub(super) fn apply() {} }
mod port_index_058668d214ad { pub(super) fn apply() {} }
mod port_index_fd8ae4215bf0 { pub(super) fn apply() {} }
mod port_index_bbcd2fa46c52 { pub(super) fn apply() {} }
mod port_index_1fc1652ea677 { pub(super) fn apply() {} }
mod port_index_67b0a4ba1a47 { pub(super) fn apply() {} }
mod port_index_41875f69ce69 { pub(super) fn apply() {} }
mod port_index_6fae97aa0ad9 { pub(super) fn apply() {} }
mod port_index_c2c8a4cd9c0e { pub(super) fn apply() {} }
mod port_index_08ec43ea272c { pub(super) fn apply() {} }
mod port_index_c97c091f77b6 { pub(super) fn apply() {} }
mod port_index_b3fbfdbabc4a { pub(super) fn apply() {} }
mod port_index_8b7299f80a7d { pub(super) fn apply() {} }
mod port_index_7975f954095f { pub(super) fn apply() {} }
mod port_index_47dde33c0372 { pub(super) fn apply() {} }
mod port_index_370fcad03dc0 { pub(super) fn apply() {} }
mod port_index_63edd70eac0c { pub(super) fn apply() {} }
mod port_index_e9e5925c2d01 { pub(super) fn apply() {} }
mod port_index_406bfe38c965 { pub(super) fn apply() {} }
mod port_index_be81d2565798 { pub(super) fn apply() {} }
mod port_index_589d181dc6b4 { pub(super) fn apply() {} }
mod port_index_47b6155559ff { pub(super) fn apply() {} }
mod port_index_99132de8cdbc { pub(super) fn apply() {} }
mod port_index_abc260d9e761 { pub(super) fn apply() {} }
mod port_index_3f284fa223b7 { pub(super) fn apply() {} }
mod port_index_c84914e529ec { pub(super) fn apply() {} }
mod port_index_8604c38b2953 { pub(super) fn apply() {} }
mod port_index_e16fdb1b9b47 { pub(super) fn apply() {} }
mod port_index_7bf52b1f75c1 { pub(super) fn apply() {} }
mod port_index_1e851f84ab18 { pub(super) fn apply() {} }
mod port_index_11bbe2d1196e { pub(super) fn apply() {} }
mod port_index_94aa409e4eae { pub(super) fn apply() {} }
mod port_index_cfb50cccc57e { pub(super) fn apply() {} }
mod port_index_8265f3b69f0b { pub(super) fn apply() {} }
mod port_index_ef4e656fdc02 { pub(super) fn apply() {} }
mod port_index_70233f65a8dd { pub(super) fn apply() {} }
mod port_index_73a242005563 { pub(super) fn apply() {} }
mod port_index_03e4a4aedd8d { pub(super) fn apply() {} }
mod port_index_0342ba4e5357 { pub(super) fn apply() {} }
mod port_index_6b6bafe1e8ee { pub(super) fn apply() {} }
mod port_index_80796f0459e4 { pub(super) fn apply() {} }
mod port_index_c46f74ede7bf { pub(super) fn apply() {} }
mod port_index_62442cd85295 { pub(super) fn apply() {} }
mod port_index_cdd72e9993eb { pub(super) fn apply() {} }
mod port_index_e7713b83c54a { pub(super) fn apply() {} }
mod port_index_1dacb5752bcb { pub(super) fn apply() {} }
mod port_index_73a35b170c1a { pub(super) fn apply() {} }
mod port_index_7432810462b5 { pub(super) fn apply() {} }
mod port_index_b4e93a890fbb { pub(super) fn apply() {} }
mod port_index_fd20ec5f6437 { pub(super) fn apply() {} }
mod port_index_dbb60881f36f { pub(super) fn apply() {} }
mod port_index_17b98878221e { pub(super) fn apply() {} }
mod port_index_d83b3759f820 { pub(super) fn apply() {} }
mod port_index_65920657c88b { pub(super) fn apply() {} }
mod port_index_0cdc64368c69 { pub(super) fn apply() {} }
mod port_index_3a32d9871e6d { pub(super) fn apply() {} }
mod port_index_b141e92dd8c1 { pub(super) fn apply() {} }
mod port_index_f2777548178b { pub(super) fn apply() {} }
mod port_index_f5e933d03c1c { pub(super) fn apply() {} }
mod port_index_73121531bba2 { pub(super) fn apply() {} }
mod port_index_d83057ffe067 { pub(super) fn apply() {} }
mod port_index_8d26ec5f3494 { pub(super) fn apply() {} }
