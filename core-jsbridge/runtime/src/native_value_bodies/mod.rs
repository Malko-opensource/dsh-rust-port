pub use crate::predicate_consumers::Projection;
use crate::native_predicates::{PredicateError,kind_in,text_is,field,required_field,every};
use crate::wire::JsonKind;
use crate::wire_json::JsonRef;

fn borrowed(value:Option<JsonRef<'_>>) -> Projection<'_> {
    value.map_or(Projection::Undefined,Projection::Borrowed)
}
fn truthy(value:Option<JsonRef<'_>>) -> bool {
    match value.map(JsonRef::kind) {
        None | Some(JsonKind::Null) => false,
        Some(JsonKind::Bool) => value.and_then(JsonRef::boolean)==Some(true),
        Some(JsonKind::Text) => value.and_then(JsonRef::text).is_some_and(|s| !s.0.is_empty()),
        Some(JsonKind::Number) => value.and_then(JsonRef::number).is_some_and(|n| n!=0.0 && !n.is_nan()),
        Some(JsonKind::Array | JsonKind::Object) => true,
    }
}

pub mod port_index_bc525eb6b210;
pub mod port_failure_7cbb3dacebc1;
pub mod port_index_59c8742e1990;
pub mod port_versions_8775ea9e74ea;
pub mod port_files_4b104e93cafb;
pub mod port_search_1d5789e4749e;
pub mod port_ptc_c29df4c9f12f;
pub mod port_pipeline_64e62939fedf;
pub mod port_recorder_6440ca50fe0d;
pub mod port_index_3ede261ad6b1;
pub mod port_index_991c9f341675;
pub mod port_host_ops_88d7d17306dc;
pub mod port_values_828f9af6f54b;
pub mod port_index_24f5a4658bcf;
pub mod port_server_form_48509ea701c9;
pub mod port_projection_858279f5c4d5;
pub mod port_server_d8313cf5743c;
pub mod port_threads_14eafb5b5dcb;
pub mod port_urls_0ec2464a41e3;
pub mod port_writes_85dc0dbdeddd;
pub mod port_commands_5b7acaec162b;
pub mod port_codec_2aa364370190;
pub mod port_config_460dceafa9e1;
pub mod port_config_cdea2741af1c;
pub mod port_media_d313718be4c6;
pub mod port_runtime_90b676ec33b7;
pub mod port_keys_469791d58541;
pub mod port_fork_lineage_27c944c3e213;
pub mod port_fork_errors_261df282cb45;
pub mod port_fork_policy_5410ab17e338;
pub mod port_fork_registry_6c089e878690;
pub mod port_owner_http_routes_3d5193ae43c3;
pub mod port_owner_persistence_8babed3ec212;
pub mod port_share_host_f9ff66bfaf43;
pub mod port_tunnel_supervision_e3098123f0fa;
pub mod port_tunnel_worker_088c0185444a;
pub mod port_viewer_access_policy_518a9fd6884e;
pub mod port_viewer_principal_393eb96a0614;
pub mod port_index_a4ce7f0c42c2;
pub mod port_config_759d8f883018;
pub mod port_run_6157e4d5fc20;
pub mod port_session_363d515719be;
pub mod port_config_dc15192668fb;
pub mod port_tasks_d4462c4a6bcb;
pub mod port_index_fde9d6691d07;
pub mod port_presentation_2d66e5cd9127;
pub mod port_repository_31cb6c22c9ea;
pub mod port_fixture_manifest_d72cdad2aea0;
pub mod port_image_manifest_c7de8a1be0c1;
pub mod port_fs_bd77e5194afb;
pub mod port_koffi_3d470c62979c;
pub mod port_memory_719f0790ea38;
pub mod port_guard_ac63fff0d692;
pub mod port_index_97cc1026b3eb;
pub mod port_index_5cfc1b44817c;
pub mod port_diff_88dd40bbbdff;
pub mod port_fold_25c529fced2b;
pub mod port_native_picker_24c18ce49dfc;
pub mod port_index_47e9a065b34b;
pub mod port_listing_f9e2bc4fd4c8;
pub mod port_context_8b644e5d39d3;
pub mod port_usage_projection_9b900153a85b;
pub mod port_translate_1feb81815636;
pub mod port_index_778939afb9f5;
pub mod port_client_dcf93315b355;
pub mod port_transport_1630726d30d3;
pub mod port_tracing_1bcc110af7b5;
pub mod port_projection_f4b42c07bf7f;
pub mod port_index_f6244cd2c458;
pub mod port_index_e151dee72049;
pub mod port_spec_f25c170baff1;
pub mod port_run_c42408f2c180;
pub mod port_run_4e4a529bc489;
pub mod port_wire_806a2a188a7d;
pub mod port_activation_0ef033c7b02e;
pub mod port_continuation_messages_7dc1a589d602;
pub mod port_fixtures_7d630c17d33e;
pub mod port_remote_mock_3888cfa38423;
pub mod port_analyzer_3ef7e0b374fe;
pub mod port_renderer_926f62df28b6;
pub mod port_tool_schema_c137fe349e7c;
pub mod port_install_1cd17d2cc3bb;
pub mod port_fetch_2941b76dee3f;
