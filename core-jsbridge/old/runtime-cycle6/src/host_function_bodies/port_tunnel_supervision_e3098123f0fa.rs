#![allow(non_snake_case, unused_parens, unused_variables, unused_mut, clippy::needless_return)]
use super::*;

pub fn f_refreshedShareTitle(arg0: &[u16], arg1: &Value) -> Result<Value, EvaluationError> {
    let result = (|| -> Result<Value, EvaluationError> {
        return Ok(if truth(&{ let left = { let left = Value::Boolean(equal(&(type_name(&arg1.clone())), &(Value::Text(WireText(vec![115,116,114,105,110,103]))))); if truth(&left) { Value::Boolean(!equal(&(arg1.clone()), &(Value::Text(WireText(vec![]))))) } else { left } }; if truth(&left) { Value::Boolean(!equal(&(arg1.clone()), &(Value::Text(WireText(arg0.to_vec()))))) } else { left } }) { arg1.clone() } else { Value::Undefined });
    })()?;
    Ok(result)
 }
