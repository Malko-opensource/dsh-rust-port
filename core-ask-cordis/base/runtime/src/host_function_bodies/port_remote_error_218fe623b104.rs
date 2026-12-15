#![allow(non_snake_case, unused_parens, unused_variables, unused_mut, clippy::needless_return)]
use super::*;

pub fn f_remoteErrorOf(arg0: &Value) -> Result<Value, EvaluationError> {
    let result = (|| -> Result<Value, EvaluationError> {
        if truth(&({ let left = { let left = { let left = Value::Boolean(equal(&(type_name(&arg0.clone())), &(Value::Text(WireText(vec![111,98,106,101,99,116]))))); if truth(&left) { Value::Boolean(!equal(&(arg0.clone()), &(Value::Null))) } else { left } }; if truth(&left) { Value::Boolean(equal(&(get(arg0.clone(), WireText(vec![105,115,68,83,72,82,101,109,111,116,101,69,114,114,111,114]))?), &(Value::Boolean(true)))) } else { left } }; if truth(&left) { Value::Boolean(equal(&(type_name(&get(arg0.clone(), WireText(vec![99,111,100,101]))?)), &(Value::Text(WireText(vec![115,116,114,105,110,103]))))) } else { left } })) { return Ok(arg0.clone()); }
        return Ok(Value::Undefined);
    })()?;
    Ok(result)
 }
