#![allow(non_snake_case, unused_parens, unused_variables, unused_mut, clippy::needless_return)]
use super::*;

pub fn f_hasDeepSeekWebCredential(arg0: &Value) -> Result<bool, EvaluationError> {
    let result = (|| -> Result<Value, EvaluationError> {
        return Ok(Value::Boolean(match (get(get(arg0.clone(), WireText(vec![115,111,117,114,99,101,115]))?, WireText(vec![108,101,110,103,116,104]))?, Value::Number(f64::from_bits(0x0000000000000000))) { (Value::Number(a), Value::Number(b)) => a > b, (Value::Text(a), Value::Text(b)) => a.0 > b.0, _ => return Err(EvaluationError::OutsideDomain) }));
    })()?;
    bool_value(result)
 }
