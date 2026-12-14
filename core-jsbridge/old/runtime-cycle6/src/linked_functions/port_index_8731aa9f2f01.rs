#![allow(non_snake_case, unused_parens, unused_variables, dead_code)]

pub(crate) fn f_linked_expression_at_2358(p_endpoint: &[u16], p_baseURL: &[u16]) -> super::LinkedValue {
    return super::LinkedValue::Object(vec![("consumer", super::LinkedValue::Text((crate::scalar_declarations::port_index_8731aa9f2f01::C_name).to_vec())), ("accepts", super::LinkedValue::Array(vec![super::LinkedValue::Text((&[97u16, 99u16, 99u16, 111u16, 117u16, 110u16, 116u16][..]).to_vec())])), ("billing", super::LinkedValue::Text((&[97u16, 99u16, 99u16, 111u16, 117u16, 110u16, 116u16][..]).to_vec())), ("destination", super::LinkedValue::Object(vec![("url", super::LinkedValue::Text((p_endpoint).to_vec()))])), ("connections", super::LinkedValue::Object(vec![("account", super::LinkedValue::Object(vec![("baseURL", super::LinkedValue::Text((p_baseURL).to_vec()))]))]))]);
}

