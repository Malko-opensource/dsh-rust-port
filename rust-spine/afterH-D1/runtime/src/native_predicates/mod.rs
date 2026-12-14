use crate::wire::JsonKind;
use crate::wire_json::JsonRef;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PredicateError {
    pub receiver: &'static str,
    pub property: &'static str,
}
impl std::fmt::Display for PredicateError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Cannot read properties of {} (reading '{}')", self.receiver, self.property)
    }
}
impl std::error::Error for PredicateError {}

pub(crate) fn kind_in(value: Option<JsonRef<'_>>, mask: u8) -> bool {
    let flag = match value.map(JsonRef::kind) {
        None => 1, Some(JsonKind::Null) => 2, Some(JsonKind::Bool) => 4,
        Some(JsonKind::Number) => 8, Some(JsonKind::Text) => 16,
        Some(JsonKind::Array) => 32, Some(JsonKind::Object) => 64,
    };
    flag & mask != 0
}
pub(crate) fn text_is(value: Option<JsonRef<'_>>, units: &[u16]) -> bool {
    value.and_then(JsonRef::text).is_some_and(|text| text.0.as_slice() == units)
}
pub(crate) fn field<'a>(value: Option<JsonRef<'a>>, _name: &str, key: &[u16]) -> Option<JsonRef<'a>> {
    value.and_then(|v| v.field(key))
}
pub(crate) fn required_field<'a>(value: Option<JsonRef<'a>>, name: &'static str, key: &[u16]) -> Result<Option<JsonRef<'a>>, PredicateError> {
    match value.map(JsonRef::kind) {
        None => Err(PredicateError {receiver: "undefined", property: name}),
        Some(JsonKind::Null) => Err(PredicateError {receiver: "null", property: name}),
        _ => Ok(field(value, name, key)),
    }
}
pub(crate) fn every(value: Option<JsonRef<'_>>, mut check: impl FnMut(JsonRef<'_>) -> Result<bool, PredicateError>) -> Result<bool, PredicateError> {
    for item in value.and_then(JsonRef::items).expect("Array.isArray guard") {
        if !check(item)? { return Ok(false); }
    }
    Ok(true)
}

pub mod port_packages_21a8ad309533;
pub mod port_observe_0946e56fc6a9;
pub mod port_agent_1c5f5becb3f4;
pub mod port_collect_0b257686ec44;
pub mod port_resolver_87a4bbf23c10;
pub mod port_error_b238a58004fa;
pub mod port_remote_auth_8d1cda18f9ad;
pub mod port_changes_1247342155fa;
pub mod port_presented_f30309e3d4c3;
pub mod port_config_34b494fe9340;
pub mod port_checkpoint_493a229b76e2;
pub mod port_index_8462bd13cb78;
pub mod port_state_d68b4652d7fa;
pub mod port_capture_be415b27c572;
pub mod port_git_e7074c76645e;
pub mod port_outputs_d459abcbd5d8;
pub mod port_index_991c9f341675;
pub mod port_module_12f394475a09;
pub mod port_graphql_35547a5da2bb;
pub mod port_provider_6ddd83ea0725;
pub mod port_review_75f04d321673;
pub mod port_matcher_8ab8642cb148;
pub mod port_state_fedb24ae241e;
pub mod port_debugger_a441dbe17ac4;
pub mod port_sources_37fdcf62c6e4;
pub mod port_values_8a8ae3fa86b2;
pub mod port_tunnel_protocol_ef7581a6b8cd;
pub mod port_fork_registry_6c089e878690;
pub mod port_owner_persistence_8babed3ec212;
pub mod port_relay_h2_idle_f78fbffca63b;
pub mod port_wire_json_6811d2ddbe83;
pub mod port_viewer_channel_5b22db812a47;
pub mod port_index_fde9d6691d07;
pub mod port_storage_3d0c1ab5f63b;
pub mod port_image_manifest_c7de8a1be0c1;
pub mod port_module_loader_f975b5c9dec4;
pub mod port_async_hooks_d8a3f0ec6198;
pub mod port_protocol_39a4072dfc76;
pub mod port_guard_ac63fff0d692;
pub mod port_sandbox_b099cf1e5a9b;
pub mod port_skill_3930ab4ad764;
pub mod port_presentation_276090e809d6;
pub mod port_diff_88dd40bbbdff;
pub mod port_fold_25c529fced2b;
pub mod port_index_778d8e5fdde5;
pub mod port_browser_auth_4b3b60930478;
pub mod port_resolver_82b1bc605dac;
pub mod port_index_dafad863b284;
pub mod port_projection_70ffbbee7df6;
pub mod port_upload_index_b73d4f8b1fec;
pub mod port_translate_1feb81815636;
pub mod port_account_1bb35e4b396a;
pub mod port_tools_5e7768f95749;
pub mod port_protocol_4db0e23dde4f;
pub mod port_client_dcf93315b355;
pub mod port_index_bb684124678f;
pub mod port_filters_b16d47f69710;
pub mod port_index_2be577f46e6c;
pub mod port_descriptor_007842c7c647;
pub mod port_model_selection_34b465487ef7;
pub mod port_runner_protocol_d7d59f23900d;
pub mod port_windows_job_7bf68eff7711;
pub mod port_index_fb832be84ad7;
pub mod port_index_d7de05a04d14;
pub mod port_remote_mock_3888cfa38423;
pub mod port_identity_df920718672e;
pub mod port_launcher_3b7b9e9c040a;
pub mod port_suite_af70953567f0;
pub mod port_cordis_catalog_2bdc56126a14;
pub mod port_renderer_926f62df28b6;
pub mod port_tsdown_plugin_1ceb7d1eb52e;
pub mod port_path_opener_6bbab9daa71f;
pub mod port_search_db37f924b981;
pub mod port_transport_3a6fe425b508;
