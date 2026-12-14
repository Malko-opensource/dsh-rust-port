#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_McpAccountKey {
    #[serde(rename = "status.checking")] V_status_checking,
    #[serde(rename = "status.disconnected")] V_status_disconnected,
    #[serde(rename = "status.waiting-browser")] V_status_waiting_browser,
    #[serde(rename = "status.authorizing")] V_status_authorizing,
    #[serde(rename = "status.connecting")] V_status_connecting,
    #[serde(rename = "status.connected")] V_status_connected,
    #[serde(rename = "status.reconnect")] V_status_reconnect,
    #[serde(rename = "status.unavailable")] V_status_unavailable,
    #[serde(rename = "detail.reconnect.expired")] V_detail_reconnect_expired,
    #[serde(rename = "detail.reconnect.binding")] V_detail_reconnect_binding,
    #[serde(rename = "detail.unavailable")] V_detail_unavailable,
    #[serde(rename = "hostBrowser")] V_hostBrowser,
    #[serde(rename = "failed")] V_failed,
    #[serde(rename = "action.reconnect")] V_action_reconnect,
    #[serde(rename = "action.open")] V_action_open,
    #[serde(rename = "action.cancel")] V_action_cancel,
    #[serde(rename = "action.signOut")] V_action_signOut,
    #[serde(rename = "action.reauthorize")] V_action_reauthorize,
    #[serde(rename = "action.retry")] V_action_retry,
    #[serde(rename = "badge.connected")] V_badge_connected,
    #[serde(rename = "badge.disconnected")] V_badge_disconnected,
    #[serde(rename = "badge.reconnect")] V_badge_reconnect,
    #[serde(rename = "badge.unavailable")] V_badge_unavailable,
    #[serde(rename = "badge.connecting")] V_badge_connecting,
}
impl T_McpAccountKey {
    pub const ALL: &'static [Self] = &[Self::V_status_checking, Self::V_status_disconnected, Self::V_status_waiting_browser, Self::V_status_authorizing, Self::V_status_connecting, Self::V_status_connected, Self::V_status_reconnect, Self::V_status_unavailable, Self::V_detail_reconnect_expired, Self::V_detail_reconnect_binding, Self::V_detail_unavailable, Self::V_hostBrowser, Self::V_failed, Self::V_action_reconnect, Self::V_action_open, Self::V_action_cancel, Self::V_action_signOut, Self::V_action_reauthorize, Self::V_action_retry, Self::V_badge_connected, Self::V_badge_disconnected, Self::V_badge_reconnect, Self::V_badge_unavailable, Self::V_badge_connecting];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_status_checking => "status.checking",
            Self::V_status_disconnected => "status.disconnected",
            Self::V_status_waiting_browser => "status.waiting-browser",
            Self::V_status_authorizing => "status.authorizing",
            Self::V_status_connecting => "status.connecting",
            Self::V_status_connected => "status.connected",
            Self::V_status_reconnect => "status.reconnect",
            Self::V_status_unavailable => "status.unavailable",
            Self::V_detail_reconnect_expired => "detail.reconnect.expired",
            Self::V_detail_reconnect_binding => "detail.reconnect.binding",
            Self::V_detail_unavailable => "detail.unavailable",
            Self::V_hostBrowser => "hostBrowser",
            Self::V_failed => "failed",
            Self::V_action_reconnect => "action.reconnect",
            Self::V_action_open => "action.open",
            Self::V_action_cancel => "action.cancel",
            Self::V_action_signOut => "action.signOut",
            Self::V_action_reauthorize => "action.reauthorize",
            Self::V_action_retry => "action.retry",
            Self::V_badge_connected => "badge.connected",
            Self::V_badge_disconnected => "badge.disconnected",
            Self::V_badge_reconnect => "badge.reconnect",
            Self::V_badge_unavailable => "badge.unavailable",
            Self::V_badge_connecting => "badge.connecting",
        }
    }
}
