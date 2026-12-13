#![allow(non_snake_case, unused_parens, unused_variables, unused_mut, clippy::needless_return)]
use super::*;

pub fn f_allows(arg0: &Value, arg1: &[u16]) -> Result<bool, EvaluationError> {
    let result = (|| -> Result<Value, EvaluationError> {
        return Ok({ let left = { let left = Value::Boolean(equal(&(arg0.clone()), &(Value::Undefined))); if !truth(&left) { Value::Boolean(equal(&(get(arg0.clone(), WireText(vec![108,101,110,103,116,104]))?), &(Value::Number(f64::from_bits(0x0000000000000000))))) } else { left } }; if !truth(&left) { Value::Boolean(includes(arg0.clone(), Value::Text(WireText(arg1.to_vec())))?) } else { left } });
    })()?;
    bool_value(result)
 }
