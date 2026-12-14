#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_AccountClientMetadata {
    #[serde(rename = "version", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_version: WireText,
    #[serde(rename = "locale", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_locale: WireText,
    #[serde(rename = "timezoneOffsetSeconds", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_timezoneOffsetSeconds: WireNumber,
});
pub type T_SignInAttemptId = crate::brands::port_types_48fa9957668a::T_SignInAttemptId;
crate::wire_choices!(T_SignInErrorCode, V0 => "no-response", V1 => "network", V2 => "protocol", V3 => "expired", V4 => "storage");
crate::wire_choices!(N_19_T_SignInAttemptView_f_phase, V0 => "initializing", V1 => "waiting-browser", V2 => "exchanging", V3 => "committing", V4 => "succeeded", V5 => "cancelled", V6 => "expired", V7 => "failed");
crate::named_wire_record!(T_SignInAttemptView {
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: T_SignInAttemptId,
    #[serde(rename = "phase", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_phase: N_19_T_SignInAttemptView_f_phase,
    #[serde(rename = "authorizeUrl", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_authorizeUrl: MaybeMissing<WireText>,
    #[serde(rename = "expiresAt", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_expiresAt: MaybeMissing<WireNumber>,
    #[serde(rename = "errorCode", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_errorCode: MaybeMissing<T_SignInErrorCode>,
});
crate::named_wire_record!(T_AccountLinks {
    #[serde(rename = "usageUrl", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_usageUrl: WireText,
    #[serde(rename = "topUpUrl", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_topUpUrl: WireText,
});
crate::wire_choices!(N_13_T_AccountView_f_status, V0 => "signed-out", V1 => "credential-stored");
crate::named_wire_record!(T_AccountView {
    #[serde(rename = "status", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_status: N_13_T_AccountView_f_status,
    #[serde(rename = "links", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_links: T_AccountLinks,
    #[serde(rename = "attempt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_attempt: Nullable<T_SignInAttemptView>,
});
crate::wire_choices!(N_15_T_AccountUpdate_f_type, V0 => "snapshot", V1 => "credentials-changed");
crate::named_wire_record!(T_AccountUpdate {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_15_T_AccountUpdate_f_type,
    #[serde(rename = "state", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_state: T_AccountView,
});
pub type T_AccountUserId = crate::brands::port_types_48fa9957668a::T_AccountUserId;
crate::named_wire_record!(T_AccountProfile {
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: Nullable<T_AccountUserId>,
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: Nullable<WireText>,
    #[serde(rename = "contact", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_contact: Nullable<WireText>,
    #[serde(rename = "avatarUrl", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_avatarUrl: MaybeMissing<Nullable<WireText>>,
});
crate::wire_choices!(N_15_T_AccountWallet_f_currency, V0 => "CNY", V1 => "USD");
crate::named_wire_record!(T_AccountWallet {
    #[serde(rename = "currency", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_currency: N_15_T_AccountWallet_f_currency,
    #[serde(rename = "balance", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_balance: WireText,
});
crate::wire_choices!(N_39_N_31_N_16_T_AccountDetails_f_profile_V0_f_status, V0 => "ready");
crate::named_wire_record!(N_31_N_16_T_AccountDetails_f_profile_V0 {
    #[serde(rename = "status", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_status: N_39_N_31_N_16_T_AccountDetails_f_profile_V0_f_status,
    #[serde(rename = "value", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_value: T_AccountProfile,
});
crate::wire_choices!(N_39_N_31_N_16_T_AccountDetails_f_profile_V1_f_status, V0 => "failed");
crate::named_wire_record!(N_31_N_16_T_AccountDetails_f_profile_V1 {
    #[serde(rename = "status", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_status: N_39_N_31_N_16_T_AccountDetails_f_profile_V1_f_status,
});
crate::tagged_wire_union!(N_16_T_AccountDetails_f_profile, "status",
    V0(N_31_N_16_T_AccountDetails_f_profile_V0) => ["ready"],
    V1(N_31_N_16_T_AccountDetails_f_profile_V1) => ["failed"],
);
impl N_16_T_AccountDetails_f_profile {
    pub fn from_ready(f_value: T_AccountProfile) -> Self { Self::V0(N_31_N_16_T_AccountDetails_f_profile_V0 { f_status: N_39_N_31_N_16_T_AccountDetails_f_profile_V0_f_status::V0, f_value }) }
    pub fn from_failed() -> Self { Self::V1(N_31_N_16_T_AccountDetails_f_profile_V1 { f_status: N_39_N_31_N_16_T_AccountDetails_f_profile_V1_f_status::V0 }) }
}
crate::wire_choices!(N_39_N_31_N_16_T_AccountDetails_f_balance_V0_f_status, V0 => "ready");
crate::named_wire_record!(N_31_N_16_T_AccountDetails_f_balance_V0 {
    #[serde(rename = "status", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_status: N_39_N_31_N_16_T_AccountDetails_f_balance_V0_f_status,
    #[serde(rename = "value", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_value: Vec<T_AccountWallet>,
    #[serde(rename = "bonusWallets", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_bonusWallets: Vec<T_AccountWallet>,
});
crate::wire_choices!(N_39_N_31_N_16_T_AccountDetails_f_balance_V1_f_status, V0 => "failed");
crate::named_wire_record!(N_31_N_16_T_AccountDetails_f_balance_V1 {
    #[serde(rename = "status", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_status: N_39_N_31_N_16_T_AccountDetails_f_balance_V1_f_status,
});
crate::tagged_wire_union!(N_16_T_AccountDetails_f_balance, "status",
    V0(N_31_N_16_T_AccountDetails_f_balance_V0) => ["ready"],
    V1(N_31_N_16_T_AccountDetails_f_balance_V1) => ["failed"],
);
impl N_16_T_AccountDetails_f_balance {
    pub fn from_ready(f_value: Vec<T_AccountWallet>, f_bonusWallets: Vec<T_AccountWallet>) -> Self { Self::V0(N_31_N_16_T_AccountDetails_f_balance_V0 { f_status: N_39_N_31_N_16_T_AccountDetails_f_balance_V0_f_status::V0, f_value, f_bonusWallets }) }
    pub fn from_failed() -> Self { Self::V1(N_31_N_16_T_AccountDetails_f_balance_V1 { f_status: N_39_N_31_N_16_T_AccountDetails_f_balance_V1_f_status::V0 }) }
}
crate::named_wire_record!(T_AccountDetails {
    #[serde(rename = "profile", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_profile: N_16_T_AccountDetails_f_profile,
    #[serde(rename = "balance", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_balance: N_16_T_AccountDetails_f_balance,
});
pub type T_AccountNotificationId = crate::brands::port_types_48fa9957668a::T_AccountNotificationId;
crate::wire_choices!(T_AccountNotificationEvent, V0 => "displayed", V1 => "cta_clicked", V2 => "dismissed");
crate::wire_choices!(N_27_T_AccountNotificationAction_f_style, V0 => "primary", V1 => "secondary");
crate::wire_choices!(N_49_N_41_N_27_T_AccountNotificationAction_f_target_V0_f_type, V0 => "app_route");
crate::wire_choices!(N_49_N_41_N_27_T_AccountNotificationAction_f_target_V0_f_name, V0 => "account");
crate::named_wire_record!(N_41_N_27_T_AccountNotificationAction_f_target_V0 {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_49_N_41_N_27_T_AccountNotificationAction_f_target_V0_f_type,
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: N_49_N_41_N_27_T_AccountNotificationAction_f_target_V0_f_name,
});
crate::wire_choices!(N_49_N_41_N_27_T_AccountNotificationAction_f_target_V1_f_type, V0 => "dismiss");
crate::named_wire_record!(N_41_N_27_T_AccountNotificationAction_f_target_V1 {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_49_N_41_N_27_T_AccountNotificationAction_f_target_V1_f_type,
});
crate::tagged_wire_union!(N_27_T_AccountNotificationAction_f_target, "type",
    V0(N_41_N_27_T_AccountNotificationAction_f_target_V0) => ["app_route"],
    V1(N_41_N_27_T_AccountNotificationAction_f_target_V1) => ["dismiss"],
);
impl N_27_T_AccountNotificationAction_f_target {
    pub fn from_app_route(f_name: N_49_N_41_N_27_T_AccountNotificationAction_f_target_V0_f_name) -> Self { Self::V0(N_41_N_27_T_AccountNotificationAction_f_target_V0 { f_type: N_49_N_41_N_27_T_AccountNotificationAction_f_target_V0_f_type::V0, f_name }) }
    pub fn from_dismiss() -> Self { Self::V1(N_41_N_27_T_AccountNotificationAction_f_target_V1 { f_type: N_49_N_41_N_27_T_AccountNotificationAction_f_target_V1_f_type::V0 }) }
}
crate::named_wire_record!(T_AccountNotificationAction {
    #[serde(rename = "label", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_label: WireText,
    #[serde(rename = "style", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_style: N_27_T_AccountNotificationAction_f_style,
    #[serde(rename = "target", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_target: N_27_T_AccountNotificationAction_f_target,
});
crate::named_wire_record!(T_AccountNotification {
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: T_AccountNotificationId,
    #[serde(rename = "createdAt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_createdAt: WireText,
    #[serde(rename = "displayUntil", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_displayUntil: Nullable<WireText>,
    #[serde(rename = "title", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_title: WireText,
    #[serde(rename = "body", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_body: WireText,
    #[serde(rename = "actions", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_actions: Vec<T_AccountNotificationAction>,
    #[serde(rename = "data", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_data: MaybeMissing<crate::wire_records::port_index_a7bd09005718::T_JsonValue>,
});
crate::named_wire_record!(T_AccountNotificationBatch {
    #[serde(rename = "nextPollAfterSeconds", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_nextPollAfterSeconds: WireNumber,
    #[serde(rename = "notifications", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_notifications: Vec<T_AccountNotification>,
});
crate::named_wire_record!(T_PlatformSession {
    #[serde(rename = "origin", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_origin: WireText,
    #[serde(rename = "token", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_token: WireText,
    #[serde(rename = "userId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_userId: Nullable<T_AccountUserId>,
    #[serde(rename = "embeddedPageDist", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_embeddedPageDist: MaybeMissing<WireText>,
    #[serde(rename = "requestHeaders", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_requestHeaders: MaybeMissing<crate::wire::WireMap<WireText>>,
});
