#![allow(non_snake_case, unused_parens, unused_variables, unused_mut, clippy::needless_return)]
use super::*;

pub fn f_outputLanguage(arg0: &[u16], arg1: &[u16]) -> Result<Value, EvaluationError> {
    let result = (|| -> Result<Value, EvaluationError> {
        if truth(&(Value::Boolean(equal(&(Value::Text(WireText(arg0.to_vec()))), &(Value::Text(WireText(vec![99,104,97,116]))))))) { return Ok(Value::Undefined); }
        return Ok(if truth(&Value::Boolean(equal(&(Value::Text(WireText(arg0.to_vec()))), &(Value::Text(WireText(vec![117,105])))))) { Value::Text(WireText(arg1.to_vec())) } else { Value::Text(WireText(arg0.to_vec())) });
    })()?;
    Ok(result)
 }
