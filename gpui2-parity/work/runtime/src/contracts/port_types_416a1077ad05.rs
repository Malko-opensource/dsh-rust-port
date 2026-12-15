#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_FeedbackCategory {
    #[serde(rename = "task-result")] V_task_result,
    #[serde(rename = "instruction-following")] V_instruction_following,
    #[serde(rename = "product-interaction")] V_product_interaction,
    #[serde(rename = "service-stability")] V_service_stability,
    #[serde(rename = "resource-cost")] V_resource_cost,
    #[serde(rename = "security-privacy-permission")] V_security_privacy_permission,
    #[serde(rename = "other")] V_other,
}
impl T_FeedbackCategory {
    pub const ALL: &'static [Self] = &[Self::V_task_result, Self::V_instruction_following, Self::V_product_interaction, Self::V_service_stability, Self::V_resource_cost, Self::V_security_privacy_permission, Self::V_other];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_task_result => "task-result",
            Self::V_instruction_following => "instruction-following",
            Self::V_product_interaction => "product-interaction",
            Self::V_service_stability => "service-stability",
            Self::V_resource_cost => "resource-cost",
            Self::V_security_privacy_permission => "security-privacy-permission",
            Self::V_other => "other",
        }
    }
}
