#![allow(non_snake_case, unused_parens, unused_variables, unused_mut, clippy::needless_return)]
use super::*;

pub fn f_restorable(arg0: &Value) -> Result<bool, EvaluationError> {
    let result = (|| -> Result<Value, EvaluationError> {
        return Ok({ let left = Value::Boolean(!truth(&get(arg0.clone(), WireText(vec![115,117,98,109,111,100,117,108,101]))?)); if truth(&left) { { let left = { let left = get(arg0.clone(), WireText(vec![117,110,116,114,97,99,107,101,100]))?; if !truth(&left) { Value::Boolean(equal(&(get(arg0.clone(), WireText(vec![115,116,97,116,117,115]))?), &(Value::Text(WireText(vec![109,111,100,105,102,105,101,100]))))) } else { left } }; if !truth(&left) { Value::Boolean(equal(&(get(arg0.clone(), WireText(vec![115,116,97,116,117,115]))?), &(Value::Text(WireText(vec![100,101,108,101,116,101,100]))))) } else { left } } } else { left } });
    })()?;
    bool_value(result)
 }
