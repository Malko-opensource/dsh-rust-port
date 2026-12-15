#![allow(non_snake_case, unused_parens, unused_variables, unused_mut, clippy::needless_return)]
use super::*;

pub fn f_isRemoteRef(arg0: &Value) -> Result<bool, EvaluationError> {
    let result = (|| -> Result<Value, EvaluationError> {
        return Ok({ let left = { let left = Value::Boolean(!equal(&(arg0.clone()), &(Value::Null))); if truth(&left) { Value::Boolean(string(arg0.clone())?.0.starts_with(&string(Value::Text(WireText(vec![114,101,102,115,47,114,101,109,111,116,101,115,47])))?.0)) } else { left } }; if truth(&left) { Value::Boolean(match (get(arg0.clone(), WireText(vec![108,101,110,103,116,104]))?, get(Value::Text(WireText(vec![114,101,102,115,47,114,101,109,111,116,101,115,47])), WireText(vec![108,101,110,103,116,104]))?) { (Value::Number(a), Value::Number(b)) => a > b, (Value::Text(a), Value::Text(b)) => a.0 > b.0, _ => return Err(EvaluationError::OutsideDomain) }) } else { left } });
    })()?;
    bool_value(result)
 }
