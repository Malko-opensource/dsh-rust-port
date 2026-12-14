#![allow(non_snake_case, unused_parens, unused_variables, unused_mut, clippy::needless_return)]
use super::*;

pub fn f_isRelayH2IdleTimeout(arg0: &Value) -> Result<bool, EvaluationError> {
    let result = (|| -> Result<Value, EvaluationError> {
        if truth(&({ let left = Value::Boolean(!equal(&(type_name(&arg0.clone())), &(Value::Text(WireText(vec![111,98,106,101,99,116]))))); if !truth(&left) { Value::Boolean(equal(&(arg0.clone()), &(Value::Null))) } else { left } })) { return Ok(Value::Boolean(false)); }
        let v0 = arg0.clone();
        return Ok({ let left = { let left = { let left = Value::Boolean(equal(&(get(v0.clone(), WireText(vec![110,97,109,101]))?), &(Value::Text(WireText(vec![73,110,102,111,114,109,97,116,105,111,110,97,108,69,114,114,111,114]))))); if truth(&left) { Value::Boolean(equal(&(get(v0.clone(), WireText(vec![99,111,100,101]))?), &(Value::Text(WireText(vec![85,78,68,95,69,82,82,95,73,78,70,79]))))) } else { left } }; if truth(&left) { Value::Boolean(equal(&(type_name(&get(v0.clone(), WireText(vec![109,101,115,115,97,103,101]))?)), &(Value::Text(WireText(vec![115,116,114,105,110,103]))))) } else { left } }; if truth(&left) { Value::Boolean(includes(get(v0.clone(), WireText(vec![109,101,115,115,97,103,101]))?, Value::Text(WireText(vec![115,111,99,107,101,116,32,105,100,108,101,32,116,105,109,101,111,117,116])))?) } else { left } });
    })()?;
    bool_value(result)
 }
