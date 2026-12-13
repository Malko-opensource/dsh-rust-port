#![allow(non_snake_case, unused_parens, unused_variables, unused_mut, clippy::needless_return)]
use super::*;

pub fn f_waitsForInput(arg0: &Value, arg1: &Value) -> Result<bool, EvaluationError> {
    let result = (|| -> Result<Value, EvaluationError> {
        return Ok({ let left = Value::Boolean(!equal(&(arg1.clone()), &(Value::Undefined))); if truth(&left) { { let left = Value::Boolean(equal(&(get(arg1.clone(), WireText(vec![112,114,111,99,101,115,115,71,114,111,117,112,73,100]))?), &(get(arg0.clone(), WireText(vec![112,105,100]))?))); if !truth(&left) { get(arg1.clone(), WireText(vec![105,110,112,117,116,87,97,105,116,105,110,103]))? } else { left } } } else { left } });
    })()?;
    bool_value(result)
 }
