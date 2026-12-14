#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(T_OnboardingPage, V0 => "onboarding_welcome", V1 => "onboarding_recharge", V2 => "onboarding_use_case", V3 => "onboarding_process");
crate::wire_choices!(T_SidebarAnalyticsEntry, V0 => "new_session", V1 => "plugin", V2 => "cron", V3 => "more");
crate::wire_choices!(T_SidebarAnalyticsPosition, V0 => "sidebar", V1 => "sidebar_more", V2 => "titlebar");
crate::wire_choices!(T_EntryAnalyticsRegion, V0 => "sidebar", V1 => "conversation", V2 => "rightbar");
crate::wire_choices!(T_AnalyticsPreset, V0 => "creator", V1 => "ptc", V2 => "minimal", V3 => "standard");
crate::wire_choices!(N_40_N_17_T_ProductEventMap_f_auth_page_click_f_button_name, V0 => "sign_in", V1 => "api-key");
crate::named_wire_record!(N_17_T_ProductEventMap_f_auth_page_click {
    #[serde(rename = "button_name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_button_name: N_40_N_17_T_ProductEventMap_f_auth_page_click_f_button_name,
});
crate::named_wire_record!(N_17_T_ProductEventMap_f_onboarding_page_view {
    #[serde(rename = "page_name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_page_name: T_OnboardingPage,
});
crate::wire_choices!(N_46_N_17_T_ProductEventMap_f_onboarding_page_click_f_button_name, V0 => "next", V1 => "back", V2 => "skip", V3 => "charge", V4 => "later", V5 => "continue");
crate::wire_choices!(N_46_N_17_T_ProductEventMap_f_onboarding_page_click_f_selected_content, V0 => "office", V1 => "code", V2 => "code_office", V3 => "focus_result", V4 => "key_detail", V5 => "full_process");
crate::named_wire_record!(N_17_T_ProductEventMap_f_onboarding_page_click {
    #[serde(rename = "page_name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_page_name: T_OnboardingPage,
    #[serde(rename = "button_name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_button_name: N_46_N_17_T_ProductEventMap_f_onboarding_page_click_f_button_name,
    #[serde(rename = "selected_content", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_selected_content: MaybeMissing<N_46_N_17_T_ProductEventMap_f_onboarding_page_click_f_selected_content>,
});
crate::wire_choices!(N_46_N_17_T_ProductEventMap_f_onboarding_popup_view_f_popup_name, V0 => "skip_charge", V1 => "skip_setting");
crate::named_wire_record!(N_17_T_ProductEventMap_f_onboarding_popup_view {
    #[serde(rename = "popup_name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_popup_name: N_46_N_17_T_ProductEventMap_f_onboarding_popup_view_f_popup_name,
});
crate::wire_choices!(N_47_N_17_T_ProductEventMap_f_onboarding_popup_click_f_popup_name, V0 => "skip_charge", V1 => "skip_setting");
crate::wire_choices!(N_47_N_17_T_ProductEventMap_f_onboarding_popup_click_f_button_name, V0 => "charge", V1 => "know", V2 => "enter", V3 => "setting", V4 => "close");
crate::named_wire_record!(N_17_T_ProductEventMap_f_onboarding_popup_click {
    #[serde(rename = "popup_name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_popup_name: N_47_N_17_T_ProductEventMap_f_onboarding_popup_click_f_popup_name,
    #[serde(rename = "button_name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_button_name: N_47_N_17_T_ProductEventMap_f_onboarding_popup_click_f_button_name,
});
crate::named_wire_record!(N_17_T_ProductEventMap_f_desktop_upgrade_download_result {
    #[serde(rename = "is_success", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_is_success: bool,
    #[serde(rename = "error_reason", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_error_reason: MaybeMissing<WireText>,
});
crate::wire_choices!(N_42_N_17_T_ProductEventMap_f_send_button_click_f_run_mode, V0 => "plan", V1 => "goal", V2 => "default");
crate::wire_choices!(N_42_N_17_T_ProductEventMap_f_send_button_click_f_msg_type, V0 => "default", V1 => "steer", V2 => "queue");
crate::wire_choices!(N_42_N_17_T_ProductEventMap_f_send_button_click_f_agent_preset, V0 => "creator", V1 => "ptc", V2 => "minimal", V3 => "standard", V4 => "other");
crate::named_wire_record!(N_17_T_ProductEventMap_f_send_button_click {
    #[serde(rename = "session_id", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_session_id: MaybeMissing<crate::brands::port_types_22a48cfd3f08::T_SessionId>,
    #[serde(rename = "model_name", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_model_name: MaybeMissing<WireText>,
    #[serde(rename = "thinking_effort", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_thinking_effort: MaybeMissing<WireText>,
    #[serde(rename = "run_mode", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_run_mode: N_42_N_17_T_ProductEventMap_f_send_button_click_f_run_mode,
    #[serde(rename = "msg_type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_msg_type: N_42_N_17_T_ProductEventMap_f_send_button_click_f_msg_type,
    #[serde(rename = "is_new_session", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_is_new_session: bool,
    #[serde(rename = "agent_preset", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_agent_preset: MaybeMissing<N_42_N_17_T_ProductEventMap_f_send_button_click_f_agent_preset>,
});
crate::named_wire_record!(N_17_T_ProductEventMap_f_model_switch {
    #[serde(rename = "session_id", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_session_id: MaybeMissing<crate::brands::port_types_22a48cfd3f08::T_SessionId>,
    #[serde(rename = "switch_from", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_switch_from: WireText,
    #[serde(rename = "switch_to", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_switch_to: WireText,
});
crate::named_wire_record!(N_17_T_ProductEventMap_f_thinking_level_switch {
    #[serde(rename = "session_id", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_session_id: MaybeMissing<crate::brands::port_types_22a48cfd3f08::T_SessionId>,
    #[serde(rename = "switch_from", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_switch_from: WireText,
    #[serde(rename = "switch_to", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_switch_to: WireText,
    #[serde(rename = "model_name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_model_name: WireText,
});
crate::wire_choices!(N_44_N_17_T_ProductEventMap_f_context_compression_f_trigger_type, V0 => "auto", V1 => "manual");
crate::named_wire_record!(N_17_T_ProductEventMap_f_context_compression {
    #[serde(rename = "session_id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_session_id: crate::brands::port_types_22a48cfd3f08::T_SessionId,
    #[serde(rename = "trigger_type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_trigger_type: N_44_N_17_T_ProductEventMap_f_context_compression_f_trigger_type,
});
crate::wire_choices!(N_45_N_17_T_ProductEventMap_f_branch_session_click_f_click_position, V0 => "footer", V1 => "sidebar");
crate::named_wire_record!(N_17_T_ProductEventMap_f_branch_session_click {
    #[serde(rename = "session_id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_session_id: crate::brands::port_types_22a48cfd3f08::T_SessionId,
    #[serde(rename = "parent_session_id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_parent_session_id: crate::brands::port_types_22a48cfd3f08::T_SessionId,
    #[serde(rename = "parent_message_id", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_parent_message_id: MaybeMissing<crate::brands::port_brand_11ab5567af1f::T_MessageId>,
    #[serde(rename = "click_position", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_click_position: N_45_N_17_T_ProductEventMap_f_branch_session_click_f_click_position,
});
crate::named_wire_record!(N_17_T_ProductEventMap_f_sidebar_menu_click {
    #[serde(rename = "menu_name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_menu_name: T_SidebarAnalyticsEntry,
    #[serde(rename = "position", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_position: MaybeMissing<T_SidebarAnalyticsPosition>,
});
crate::wire_choices!(N_45_N_17_T_ProductEventMap_f_more_menu_item_click_f_action, V0 => "browse_plugins", V1 => "create_plugin");
crate::named_wire_record!(N_17_T_ProductEventMap_f_more_menu_item_click {
    #[serde(rename = "region", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_region: T_EntryAnalyticsRegion,
    #[serde(rename = "action", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_action: N_45_N_17_T_ProductEventMap_f_more_menu_item_click_f_action,
});
crate::wire_choices!(N_44_N_17_T_ProductEventMap_f_agent_preset_switch_f_switch_from, V0 => "creator", V1 => "ptc", V2 => "minimal", V3 => "standard", V4 => "other");
crate::named_wire_record!(N_17_T_ProductEventMap_f_agent_preset_switch {
    #[serde(rename = "switch_from", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_switch_from: N_44_N_17_T_ProductEventMap_f_agent_preset_switch_f_switch_from,
    #[serde(rename = "switch_to", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_switch_to: T_AnalyticsPreset,
    #[serde(rename = "code_work_view_enabled", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_code_work_view_enabled: bool,
});
crate::named_wire_record!(N_17_T_ProductEventMap_f_code_work_view_toggle {
    #[serde(rename = "is_enabled", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_is_enabled: bool,
});
crate::wire_choices!(N_38_N_17_T_ProductEventMap_f_plugin_toggle_f_plugin_type, V0 => "plugin", V1 => "bundle");
crate::named_wire_record!(N_17_T_ProductEventMap_f_plugin_toggle {
    #[serde(rename = "plugin_name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_plugin_name: WireText,
    #[serde(rename = "plugin_type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_plugin_type: N_38_N_17_T_ProductEventMap_f_plugin_toggle_f_plugin_type,
    #[serde(rename = "is_enabled", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_is_enabled: bool,
    #[serde(rename = "is_builtin", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_is_builtin: bool,
});
crate::named_wire_record!(N_17_T_ProductEventMap_f_plugin_install_click {
    #[serde(rename = "input_value", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_input_value: WireText,
});
crate::named_wire_record!(N_17_T_ProductEventMap_f_install_plugin_result {
    #[serde(rename = "input_value", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_input_value: WireText,
    #[serde(rename = "is_success", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_is_success: bool,
    #[serde(rename = "error_reason", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_error_reason: MaybeMissing<WireText>,
    #[serde(rename = "duration", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_duration: WireNumber,
    #[serde(rename = "plugin_name", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_plugin_name: MaybeMissing<WireText>,
});
crate::named_wire_record!(N_17_T_ProductEventMap_f_confirm_uninstall_plugin {
    #[serde(rename = "plugin_name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_plugin_name: WireText,
});
crate::named_wire_record!(T_ProductEventMap {
    #[serde(rename = "desktop_app_launch", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_desktop_app_launch: crate::wire::WireMap<crate::wire::Never>,
    #[serde(rename = "auth_page_view", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_auth_page_view: crate::wire::WireMap<crate::wire::Never>,
    #[serde(rename = "auth_page_click", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_auth_page_click: N_17_T_ProductEventMap_f_auth_page_click,
    #[serde(rename = "api_key_save_click", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_api_key_save_click: crate::wire::WireMap<crate::wire::Never>,
    #[serde(rename = "onboarding_page_view", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_onboarding_page_view: N_17_T_ProductEventMap_f_onboarding_page_view,
    #[serde(rename = "onboarding_page_click", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_onboarding_page_click: N_17_T_ProductEventMap_f_onboarding_page_click,
    #[serde(rename = "onboarding_popup_view", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_onboarding_popup_view: N_17_T_ProductEventMap_f_onboarding_popup_view,
    #[serde(rename = "onboarding_popup_click", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_onboarding_popup_click: N_17_T_ProductEventMap_f_onboarding_popup_click,
    #[serde(rename = "desktop_upgrade_click", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_desktop_upgrade_click: crate::wire::WireMap<crate::wire::Never>,
    #[serde(rename = "desktop_upgrade_download_result", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_desktop_upgrade_download_result: N_17_T_ProductEventMap_f_desktop_upgrade_download_result,
    #[serde(rename = "desktop_upgrade_install_restart_click", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_desktop_upgrade_install_restart_click: crate::wire::WireMap<crate::wire::Never>,
    #[serde(rename = "send_button_click", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_send_button_click: N_17_T_ProductEventMap_f_send_button_click,
    #[serde(rename = "model_switch", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_model_switch: N_17_T_ProductEventMap_f_model_switch,
    #[serde(rename = "thinking_level_switch", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_thinking_level_switch: N_17_T_ProductEventMap_f_thinking_level_switch,
    #[serde(rename = "context_compression", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_context_compression: N_17_T_ProductEventMap_f_context_compression,
    #[serde(rename = "branch_session_click", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_branch_session_click: N_17_T_ProductEventMap_f_branch_session_click,
    #[serde(rename = "sidebar_menu_click", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sidebar_menu_click: N_17_T_ProductEventMap_f_sidebar_menu_click,
    #[serde(rename = "more_menu_item_click", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_more_menu_item_click: N_17_T_ProductEventMap_f_more_menu_item_click,
    #[serde(rename = "agent_preset_switch", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_agent_preset_switch: N_17_T_ProductEventMap_f_agent_preset_switch,
    #[serde(rename = "code_work_view_toggle", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_code_work_view_toggle: N_17_T_ProductEventMap_f_code_work_view_toggle,
    #[serde(rename = "plugin_toggle", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_plugin_toggle: N_17_T_ProductEventMap_f_plugin_toggle,
    #[serde(rename = "plugin_add_button_click", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_plugin_add_button_click: crate::wire::WireMap<crate::wire::Never>,
    #[serde(rename = "plugin_install_click", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_plugin_install_click: N_17_T_ProductEventMap_f_plugin_install_click,
    #[serde(rename = "install_plugin_result", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_install_plugin_result: N_17_T_ProductEventMap_f_install_plugin_result,
    #[serde(rename = "confirm_uninstall_plugin", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_confirm_uninstall_plugin: N_17_T_ProductEventMap_f_confirm_uninstall_plugin,
});
