#![allow(non_snake_case, unused_parens, unused_variables, unused_mut, clippy::needless_return)]
use super::*;

pub fn f_replayState(arg0: &[u16], arg1: &Value) -> Result<Value, EvaluationError> {
    let result = (|| -> Result<Value, EvaluationError> {
        return Ok({ let mut fields = Vec::new(); fields.push((WireText(vec![114,101,115,112,111,110,115,101]), { let mut fields = Vec::new(); fields.push((WireText(vec![107,105,110,100]), Value::Text(WireText(vec![100,101,101,112,115,101,101,107,45,109,101,115,115,97,103,101,115])))); fields.push((WireText(vec![118,101,114,115,105,111,110]), Value::Number(f64::from_bits(0x3ff0000000000000)))); fields.push((WireText(vec![109,111,100,101,108]), Value::Text(WireText(arg0.to_vec())))); record(fields) })); fields.push((WireText(vec![98,108,111,99,107,115]), arg1.clone())); record(fields) });
    })()?;
    Ok(result)
 }
