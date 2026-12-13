#![allow(non_snake_case, unused_parens, unused_variables, unused_mut, clippy::needless_return)]
use super::*;

pub fn f_summarizeStderr(arg0: &[u16], arg1: f64) -> Result<Value, EvaluationError> {
    let result = (|| -> Result<Value, EvaluationError> {
        let v0 = Value::Text(WireText(crate::scalar_ops::trim(&string(Value::Text(WireText(arg0.to_vec())))?.0).to_vec()));
        if truth(&(Value::Boolean(equal(&(get(v0.clone(), WireText(vec![108,101,110,103,116,104]))?), &(Value::Number(f64::from_bits(0x0000000000000000))))))) { return Ok(Value::Undefined); }
        return Ok(if truth(&Value::Boolean(match (get(v0.clone(), WireText(vec![108,101,110,103,116,104]))?, Value::Number(arg1)) { (Value::Number(a), Value::Number(b)) => a > b, (Value::Text(a), Value::Text(b)) => a.0 > b.0, _ => return Err(EvaluationError::OutsideDomain) })) { concatenate(Value::Text(WireText(crate::scalar_ops::slice(&string(v0.clone())?.0, numeric(Value::Number(f64::from_bits(0x0000000000000000)))?, Some(numeric(Value::Number(arg1))?)).to_vec())), Value::Text(WireText(vec![8230])))? } else { v0.clone() });
    })()?;
    Ok(result)
 }
