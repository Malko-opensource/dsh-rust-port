#![allow(non_camel_case_types, non_snake_case)]
pub type T_WebhookRuleId = crate::brand::BrandedString<super::B_WebhookRuleId>;
pub type T_WebhookSourceId = crate::brand::BrandedString<super::B_WebhookSourceId>;
pub type T_WebhookDeliveryId = crate::brand::BrandedString<super::B_WebhookDeliveryId>;
pub fn f_WebhookRuleId(value: crate::wire::WireText) -> T_WebhookRuleId { T_WebhookRuleId::new(value) }
pub fn f_WebhookSourceId(value: crate::wire::WireText) -> T_WebhookSourceId { T_WebhookSourceId::new(value) }
pub fn f_WebhookDeliveryId(value: crate::wire::WireText) -> T_WebhookDeliveryId { T_WebhookDeliveryId::new(value) }
