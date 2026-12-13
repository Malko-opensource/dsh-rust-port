#![allow(non_snake_case, unused_parens, unused_variables, unused_mut, clippy::needless_return)]
use super::*;

pub fn f_compareDisplay(arg0: &Value, arg1: &Value) -> Result<f64, EvaluationError> {
    let result = (|| -> Result<Value, EvaluationError> {
        return Ok(if truth(&Value::Boolean(match (get(arg0.clone(), WireText(vec![100,105,115,112,108,97,121]))?, get(arg1.clone(), WireText(vec![100,105,115,112,108,97,121]))?) { (Value::Number(a), Value::Number(b)) => a < b, (Value::Text(a), Value::Text(b)) => a.0 < b.0, _ => return Err(EvaluationError::OutsideDomain) })) { Value::Number(f64::from_bits(0xbff0000000000000)) } else { if truth(&Value::Boolean(match (get(arg0.clone(), WireText(vec![100,105,115,112,108,97,121]))?, get(arg1.clone(), WireText(vec![100,105,115,112,108,97,121]))?) { (Value::Number(a), Value::Number(b)) => a > b, (Value::Text(a), Value::Text(b)) => a.0 > b.0, _ => return Err(EvaluationError::OutsideDomain) })) { Value::Number(f64::from_bits(0x3ff0000000000000)) } else { Value::Number(f64::from_bits(0x0000000000000000)) } });
    })()?;
    numeric(result)
 }
