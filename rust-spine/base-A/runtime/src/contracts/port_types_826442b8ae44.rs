#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_TypertGatewayErrorCode {
    #[serde(rename = "gateway/ambiguous-endpoint")] V_gateway_ambiguous_endpoint,
    #[serde(rename = "gateway/arguments-invalid")] V_gateway_arguments_invalid,
    #[serde(rename = "gateway/binding-invalid")] V_gateway_binding_invalid,
    #[serde(rename = "gateway/context-failed")] V_gateway_context_failed,
    #[serde(rename = "gateway/context-not-found")] V_gateway_context_not_found,
    #[serde(rename = "gateway/context-unavailable")] V_gateway_context_unavailable,
    #[serde(rename = "gateway/definition-unavailable")] V_gateway_definition_unavailable,
    #[serde(rename = "gateway/input-invalid")] V_gateway_input_invalid,
    #[serde(rename = "gateway/interactions-forbidden")] V_gateway_interactions_forbidden,
    #[serde(rename = "gateway/invocation-unavailable")] V_gateway_invocation_unavailable,
    #[serde(rename = "gateway/lookup-failed")] V_gateway_lookup_failed,
    #[serde(rename = "gateway/lookup-not-found")] V_gateway_lookup_not_found,
    #[serde(rename = "gateway/lookup-unavailable")] V_gateway_lookup_unavailable,
    #[serde(rename = "gateway/method-unavailable")] V_gateway_method_unavailable,
    #[serde(rename = "gateway/peer-disposed")] V_gateway_peer_disposed,
    #[serde(rename = "gateway/protocol")] V_gateway_protocol,
    #[serde(rename = "gateway/provider-mismatch")] V_gateway_provider_mismatch,
    #[serde(rename = "gateway/result-invalid")] V_gateway_result_invalid,
    #[serde(rename = "gateway/service-unavailable")] V_gateway_service_unavailable,
    #[serde(rename = "gateway/signature-invalid")] V_gateway_signature_invalid,
    #[serde(rename = "gateway/uplink-overflow")] V_gateway_uplink_overflow,
}
impl T_TypertGatewayErrorCode {
    pub const ALL: &'static [Self] = &[Self::V_gateway_ambiguous_endpoint, Self::V_gateway_arguments_invalid, Self::V_gateway_binding_invalid, Self::V_gateway_context_failed, Self::V_gateway_context_not_found, Self::V_gateway_context_unavailable, Self::V_gateway_definition_unavailable, Self::V_gateway_input_invalid, Self::V_gateway_interactions_forbidden, Self::V_gateway_invocation_unavailable, Self::V_gateway_lookup_failed, Self::V_gateway_lookup_not_found, Self::V_gateway_lookup_unavailable, Self::V_gateway_method_unavailable, Self::V_gateway_peer_disposed, Self::V_gateway_protocol, Self::V_gateway_provider_mismatch, Self::V_gateway_result_invalid, Self::V_gateway_service_unavailable, Self::V_gateway_signature_invalid, Self::V_gateway_uplink_overflow];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_gateway_ambiguous_endpoint => "gateway/ambiguous-endpoint",
            Self::V_gateway_arguments_invalid => "gateway/arguments-invalid",
            Self::V_gateway_binding_invalid => "gateway/binding-invalid",
            Self::V_gateway_context_failed => "gateway/context-failed",
            Self::V_gateway_context_not_found => "gateway/context-not-found",
            Self::V_gateway_context_unavailable => "gateway/context-unavailable",
            Self::V_gateway_definition_unavailable => "gateway/definition-unavailable",
            Self::V_gateway_input_invalid => "gateway/input-invalid",
            Self::V_gateway_interactions_forbidden => "gateway/interactions-forbidden",
            Self::V_gateway_invocation_unavailable => "gateway/invocation-unavailable",
            Self::V_gateway_lookup_failed => "gateway/lookup-failed",
            Self::V_gateway_lookup_not_found => "gateway/lookup-not-found",
            Self::V_gateway_lookup_unavailable => "gateway/lookup-unavailable",
            Self::V_gateway_method_unavailable => "gateway/method-unavailable",
            Self::V_gateway_peer_disposed => "gateway/peer-disposed",
            Self::V_gateway_protocol => "gateway/protocol",
            Self::V_gateway_provider_mismatch => "gateway/provider-mismatch",
            Self::V_gateway_result_invalid => "gateway/result-invalid",
            Self::V_gateway_service_unavailable => "gateway/service-unavailable",
            Self::V_gateway_signature_invalid => "gateway/signature-invalid",
            Self::V_gateway_uplink_overflow => "gateway/uplink-overflow",
        }
    }
}
