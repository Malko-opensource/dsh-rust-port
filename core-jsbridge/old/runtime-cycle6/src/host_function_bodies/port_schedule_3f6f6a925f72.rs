#![allow(non_snake_case, unused_parens, unused_variables, unused_mut, clippy::needless_return)]
use super::*;

pub fn f_nextPollDelay(arg0: &Value, arg1: &Value, arg2: bool) -> Result<Value, EvaluationError> {
    let result = (|| -> Result<Value, EvaluationError> {
        if truth(&(Value::Boolean(equal(&(get(arg0.clone(), WireText(vec![115,116,97,116,101]))?), &(Value::Text(WireText(vec![109,101,114,103,101,100]))))))) { return Ok(Value::Undefined); }
        if truth(&(Value::Boolean(equal(&(get(arg0.clone(), WireText(vec![115,116,97,116,101]))?), &(Value::Text(WireText(vec![99,108,111,115,101,100]))))))) { return Ok(get(arg1.clone(), WireText(vec![105,100,108,101,73,110,116,101,114,118,97,108,77,115]))?); }
        let v0 = { let left = Value::Boolean(equal(&(get(arg0.clone(), WireText(vec![109,101,114,103,101,97,98,105,108,105,116,121]))?), &(Value::Text(WireText(vec![117,110,107,110,111,119,110]))))); if truth(&left) { Value::Boolean(!truth(&Value::Boolean(arg2))) } else { left } };
        return Ok(if truth(&{ let left = Value::Boolean(equal(&(get(arg0.clone(), WireText(vec![99,104,101,99,107,115,82,111,108,108,117,112]))?), &(Value::Text(WireText(vec![112,101,110,100,105,110,103]))))); if !truth(&left) { v0.clone() } else { left } }) { get(arg1.clone(), WireText(vec![97,99,116,105,118,101,73,110,116,101,114,118,97,108,77,115]))? } else { get(arg1.clone(), WireText(vec![105,100,108,101,73,110,116,101,114,118,97,108,77,115]))? });
    })()?;
    Ok(result)
 }
