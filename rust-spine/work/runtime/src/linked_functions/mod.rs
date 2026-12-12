#[derive(Clone, Debug, PartialEq)]
pub enum LinkedPrimitive { Text(Vec<u16>), Number(f64), Boolean(bool) }
#[derive(Clone, Debug, PartialEq)]
pub enum LinkedValue { Text(Vec<u16>), Number(f64), Boolean(bool), Null, Array(Vec<Self>), Object(Vec<(&'static str, Self)>) }

pub enum LinkedProjection<'a> {
    Input(Option<crate::wire_json::JsonRef<'a>>), Value(LinkedValue),
    Array(Vec<Self>), Object(Vec<(&'static str,Self)>),
}
#[derive(Debug, PartialEq, Eq)]
pub struct LinkedReadError { pub receiver: &'static str, pub property: &'static str }
impl std::fmt::Display for LinkedReadError {
    fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result {
        write!(f,"Cannot read properties of {} (reading '{}')",self.receiver,self.property)
    }
}
impl std::error::Error for LinkedReadError {}
fn linked_property<'a>(v:Option<crate::wire_json::JsonRef<'a>>,key:&'static str,optional:bool) ->
    Result<Option<crate::wire_json::JsonRef<'a>>,LinkedReadError> {
    use crate::wire::JsonKind;
    match v {
        None if !optional => Err(LinkedReadError{receiver:"undefined",property:key}),
        Some(r) if r.kind()==JsonKind::Null && !optional => Err(LinkedReadError{receiver:"null",property:key}),
        _ => Ok(v.and_then(|r|r.member(key))),
    }
}

pub mod port_desktop_publish_cos_ba2e580803cf;
pub mod port_file_drag_files_7bc22d5606e8;
pub mod port_keyboard_a20c6c7e23da;
pub mod port_main_31a471f6ef95;
pub mod port_operation_history_17f8f5a6f24b;
pub mod port_operation_journal_e72cab1c8b85;
pub mod port_platform_view_750d816544fc;
pub mod port_preload_mandatory_overlay_7ab411daf3d3;
pub mod port_preload_windows_aad884d34f33;
pub mod port_release_336c5fde8657;
pub mod port_runtime_tree_b0dcefeb04ae;
pub mod port_update_error_a4d626173ff0;
pub mod port_metrics_0be8f155a199;
pub mod port_agent_1c5f5becb3f4;
pub mod port_commands_9155213fbb66;
pub mod port_listener_5fa5b8438c04;
pub mod port_list_32056faabf60;
pub mod port_session_resource_d5434d34ff1c;
pub mod port_descent_a0801ea6a43a;
pub mod port_rpc_host_43efb8a5b4ca;
pub mod port_config_projection_8baf9b5157b3;
pub mod port_config_sync_1f6043d3e6a3;
pub mod port_index_3be6c00860e9;
pub mod port_environment_0d6121a3d2fc;
pub mod port_changes_1247342155fa;
pub mod port_index_fd0f814a3939;
pub mod port_theme_settings_113712965671;
pub mod port_region_683b63046fd9;
pub mod port_summarizer_2df06bd9678a;
pub mod port_tool_pairing_c4523f91eeda;
pub mod port_index_d3364b12cc59;
pub mod port_index_bf9b5b08d845;
pub mod port_index_da3197e3a560;
pub mod port_index_8726ac71a705;
pub mod port_render_152c338722fa;
pub mod port_state_d68b4652d7fa;
pub mod port_index_9d4e5e871347;
pub mod port_uri_7fab0270b108;
pub mod port_index_54c23a1fa689;
pub mod port_timestamp_24ecae2b8512;
pub mod port_index_caf737143f6f;
pub mod port_model_selection_9c76806c109c;
pub mod port_batch_56bc61713d38;
pub mod port_entries_6f3eb3c91a79;
pub mod port_index_0898023d3c9b;
pub mod port_pipeline_64e62939fedf;
pub mod port_git_e7074c76645e;
pub mod port_index_4d92e3a43a56;
pub mod port_poppler_c5ca50c9043c;
pub mod port_queue_96417c0dc5b1;
pub mod port_formats_92814179d8e1;
pub mod port_index_3ede261ad6b1;
pub mod port_index_ab23486e6d82;
pub mod port_local_diff_d07475e3b921;
pub mod port_importer_85c128399277;
pub mod port_index_53827cd17b47;
pub mod port_graphql_35547a5da2bb;
pub mod port_index_5f5cf3e13fbb;
pub mod port_provider_6ddd83ea0725;
pub mod port_viewed_3f838f3e1879;
pub mod port_index_15121e90ac94;
pub mod port_provider_442b9503264d;
pub mod port_index_a7c0eb6740a4;
pub mod port_index_055ae98f727e;
pub mod port_index_5c16db0968bf;
pub mod port_errors_7fbfa8dcdf83;
pub mod port_observation_a03fa3b7de88;
pub mod port_rpc_281661bc77ae;
pub mod port_model_0cb0c690ba55;
pub mod port_hub_4e95ce693a44;
pub mod port_runtime_rpc_b091720d9a4b;
pub mod port_source_rpc_707caf16397f;
pub mod port_viewer_dispatch_114b07ff458d;
pub mod port_index_4a9169e57597;
pub mod port_projection_61fa7c494ad1;
pub mod port_storage_05b69d9a2e2f;
pub mod port_index_8db9e0916bce;
pub mod port_fs_watch_f39a6d4a6800;
pub mod port_memory_719f0790ea38;
pub mod port_skill_87d4cf45112d;
pub mod port_index_7b4eee38d663;
pub mod port_index_7100524145ee;
pub mod port_index_a08e322071af;
pub mod port_win32_dialog_logic_abde4e3246e7;
pub mod port_win32_dialog_28c77955a825;
pub mod port_index_0d5febe48b9c;
pub mod port_resolver_82b1bc605dac;
pub mod port_index_e0ca9a359e66;
pub mod port_index_b0e5131d2a4c;
pub mod port_index_8731aa9f2f01;
pub mod port_adapter_a585f486a6bf;
pub mod port_config_32f23aca552e;
pub mod port_files_api_76ffcac12d39;
pub mod port_image_tokens_17a88a378f02;
pub mod port_listed_catalog_aa29570d7e21;
pub mod port_listing_config_347d0afdc454;
pub mod port_listing_f9e2bc4fd4c8;
pub mod port_request_files_e123912dad26;
pub mod port_serialize_c108a5575291;
pub mod port_transport_6b845f0d0dda;
pub mod port_adapter_2ac8983be640;
pub mod port_catalog_ba6163cbeab7;
pub mod port_context_8b644e5d39d3;
pub mod port_discovery_27de7c12f11f;
pub mod port_replay_06f4d11bc3c0;
pub mod port_assembler_5dcc06250cdc;
pub mod port_assistant_stream_edc117b135cd;
pub mod port_content_59512f341a98;
pub mod port_message_8794d8f04901;
pub mod port_retry_policy_ee7d0d286bda;
pub mod port_turn_usage_09a95c2042fe;
pub mod port_index_615f4f000313;
pub mod port_index_a289db22e685;
pub mod port_connection_dff794c9b25b;
pub mod port_acl_skill_55f0c762970f;
pub mod port_acl_9b54514be7d8;
pub mod port_ffi_3059364156f4;
pub mod port_domain_451bc2d21071;
pub mod port_index_defd1c5220e3;
pub mod port_storage_4e751aabfde6;
pub mod port_index_778939afb9f5;
pub mod port_api_52caa871831e;
pub mod port_launch_77fb538bea77;
pub mod port_query_activity_868e726a3f00;
pub mod port_query_content_b8dc1fb06a3c;
pub mod port_server_d7a469befeec;
pub mod port_user_questions_b82d166d4fee;
pub mod port_markdown_e4601cbc8db0;
pub mod port_index_bb684124678f;
pub mod port_query_7514ffc7b652;
pub mod port_schema_2e0d759ada2f;
pub mod port_extraction_cda38d656098;
pub mod port_filters_b16d47f69710;
pub mod port_tracing_1bcc110af7b5;
pub mod port_index_eefe002b1557;
pub mod port_list_6cdb3a00bf68;
pub mod port_codec_5d3163c4bd2b;
pub mod port_index_6659ca48354c;
pub mod port_zstd_private_decoder_1d300e2e699c;
pub mod port_codec_7efa21a24f8a;
pub mod port_migration_2cfd847ccae0;
pub mod port_frames_ff8188f3276a;
pub mod port_sqlite_cb06efa847cb;
pub mod port_projection_f4b42c07bf7f;
pub mod port_index_0e353abc3c9f;
pub mod port_index_9a73782f44c4;
pub mod port_index_2e0651680c30;
pub mod port_index_016eb8766d3a;
pub mod port_index_fb25b03a09ac;
pub mod port_index_df3d5925afb1;
pub mod port_index_85d6c2cd071a;
pub mod port_index_56f892a97841;
pub mod port_index_f02d7be611e4;
pub mod port_index_f6244cd2c458;
pub mod port_schema_c45e0b99136d;
pub mod port_index_76832941bf55;
pub mod port_index_595b85312b40;
pub mod port_index_b5cacec06a81;
pub mod port_index_187801c1e901;
pub mod port_manager_443788b2dfc0;
pub mod port_spawn_runner_fdc014c80a06;
pub mod port_spawn_2cf1cc28fd4a;
pub mod port_index_bf06110be162;
pub mod port_session_7bbcc8885980;
pub mod port_install_1cd17d2cc3bb;
pub mod port_policy_5dc8d14aad0f;
pub mod port_document_024086537917;
pub mod port_index_f86f1dd91fe3;
pub mod port_source_86861f2e4acf;
pub mod port_index_b313b5953b03;
pub mod port_cron_c37fbd9f6693;
pub mod port_rrule_b02fb4ef2b2a;
pub mod port_index_50088bb7af31;
pub mod port_partial_json_a44a45865c5e;
pub mod port_index_a0d0d3b164d8;
pub mod port_search_db37f924b981;
pub mod port_index_ba7e112955e4;
pub mod port_images_d36cf79f2677;
pub mod port_index_028a488c6dbb;
