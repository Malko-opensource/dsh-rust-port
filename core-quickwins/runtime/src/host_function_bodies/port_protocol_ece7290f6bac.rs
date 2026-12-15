#![allow(non_snake_case, unused_parens, unused_variables, unused_mut, clippy::needless_return)]
use super::*;

pub fn f_cdpError(arg0: f64, arg1: f64, arg2: &[u16]) -> Result<Value, EvaluationError> {
    let result = (|| -> Result<Value, EvaluationError> {
        return Ok({ let mut fields = Vec::new(); fields.push((WireText(vec![105,100]), Value::Number(arg0))); fields.push((WireText(vec![101,114,114,111,114]), { let mut fields = Vec::new(); fields.push((WireText(vec![99,111,100,101]), Value::Number(arg1))); fields.push((WireText(vec![109,101,115,115,97,103,101]), Value::Text(WireText(arg2.to_vec())))); record(fields) })); record(fields) });
    })()?;
    Ok(result)
 }
