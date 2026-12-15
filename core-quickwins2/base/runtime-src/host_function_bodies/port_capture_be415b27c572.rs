#![allow(non_snake_case, unused_parens, unused_variables, unused_mut, clippy::needless_return)]
use super::*;

pub fn f_sameCapture(arg0: &Value, arg1: &Value) -> Result<bool, EvaluationError> {
    let result = (|| -> Result<Value, EvaluationError> {
        if truth(&({ let left = Value::Boolean(equal(&(get(arg0.clone(), WireText(vec![107,105,110,100]))?), &(Value::Text(WireText(vec![97,98,115,101,110,116]))))); if !truth(&left) { Value::Boolean(equal(&(get(arg1.clone(), WireText(vec![107,105,110,100]))?), &(Value::Text(WireText(vec![97,98,115,101,110,116]))))) } else { left } })) { return Ok(Value::Boolean(equal(&(get(arg0.clone(), WireText(vec![107,105,110,100]))?), &(get(arg1.clone(), WireText(vec![107,105,110,100]))?)))); }
        return Ok({ let left = { let left = Value::Boolean(equal(&(get(arg0.clone(), WireText(vec![107,105,110,100]))?), &(Value::Text(WireText(vec![102,105,108,101]))))); if truth(&left) { Value::Boolean(equal(&(get(arg1.clone(), WireText(vec![107,105,110,100]))?), &(Value::Text(WireText(vec![102,105,108,101]))))) } else { left } }; if truth(&left) { Value::Boolean(equal(&(get(arg0.clone(), WireText(vec![102,105,108,101]))?), &(get(arg1.clone(), WireText(vec![102,105,108,101]))?))) } else { left } });
    })()?;
    bool_value(result)
 }
