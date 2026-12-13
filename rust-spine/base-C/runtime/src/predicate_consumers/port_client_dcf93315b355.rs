#![allow(non_snake_case,unused_parens)]
use super::*;

pub fn f_isUserQuestionRequest(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok(((((((crate::native_predicates::port_client_dcf93315b355::f_isRecord(value)? && kind_in(field(value, "requestId", &[114, 101, 113, 117, 101, 115, 116, 73, 100]), 16)) && ((field(value, "requestId", &[114, 101, 113, 117, 101, 115, 116, 73, 100]).and_then(JsonRef::text).expect("string guard").0.len() as f64) > (0f64))) && kind_in(field(value, "sessionId", &[115, 101, 115, 115, 105, 111, 110, 73, 100]), 16)) && kind_in(field(value, "questions", &[113, 117, 101, 115, 116, 105, 111, 110, 115]), 32)) && ((field(value, "questions", &[113, 117, 101, 115, 116, 105, 111, 110, 115]).and_then(JsonRef::items).expect("array guard").len() as f64) > (0f64))) && every(field(value, "questions", &[113, 117, 101, 115, 116, 105, 111, 110, 115]), |item_0| Ok(((crate::native_predicates::port_client_dcf93315b355::f_isRecord(Some(item_0))? && kind_in(field(Some(item_0), "id", &[105, 100]), 16)) && kind_in(field(Some(item_0), "question", &[113, 117, 101, 115, 116, 105, 111, 110]), 16))))?))
}
