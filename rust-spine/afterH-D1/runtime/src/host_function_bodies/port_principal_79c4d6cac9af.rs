#![allow(non_snake_case, unused_parens, unused_variables, unused_mut, clippy::needless_return)]
use super::*;

pub fn f_principalOf(arg0: &Value) -> Result<Value, EvaluationError> {
    let result = (|| -> Result<Value, EvaluationError> {
        let v0 = { let receiver = arg0.clone(); if nullish(&receiver) { Value::Undefined } else { get(get(receiver, WireText(vec![112,101,101,114]))?, WireText(vec![112,114,105,110,99,105,112,97,108]))? } };
        return Ok(if truth(&Value::Boolean(equal(&({ let receiver = v0.clone(); if nullish(&receiver) { Value::Undefined } else { get(receiver, WireText(vec![107,105,110,100]))? } }), &(Value::Text(WireText(vec![111,119,110,101,114])))))) { Value::Undefined } else { v0.clone() });
    })()?;
    Ok(result)
 }
