#![allow(non_snake_case, unused_parens, unused_variables, unused_mut, clippy::needless_return)]
use super::*;

pub fn f_forkToolDenial(arg0: &[u16], arg1: &[u16]) -> Result<Value, EvaluationError> {
    let result = (|| -> Result<Value, EvaluationError> {
        return Ok({ let mut fields = Vec::new(); fields.push((WireText(vec![114,101,97,115,111,110]), Value::Text(WireText(arg0.to_vec())))); fields.push((WireText(vec![105,110,102,111]), { let mut fields = Vec::new(); fields.push((WireText(vec![110,97,109,101]), Value::Text(WireText(vec![76,105,118,101,115,104,97,114,101,70,111,114,107,68,101,110,105,101,100,69,114,114,111,114])))); fields.push((WireText(vec![99,111,100,101]), Value::Text(WireText(arg1.to_vec())))); record(fields) })); record(fields) });
    })()?;
    Ok(result)
 }
