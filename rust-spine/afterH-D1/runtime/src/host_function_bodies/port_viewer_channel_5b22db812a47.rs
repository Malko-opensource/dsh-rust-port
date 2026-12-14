#![allow(non_snake_case, unused_parens, unused_variables, unused_mut, clippy::needless_return)]
use super::*;

pub fn f_viewerReadOnlyAnswer(arg0: &[u16]) -> Result<Value, EvaluationError> {
    let result = (|| -> Result<Value, EvaluationError> {
        return Ok({ let mut fields = Vec::new(); fields.push((WireText(vec![115,116,97,116,117,115]), Value::Number(f64::from_bits(0x4079300000000000)))); fields.push((WireText(vec![98,111,100,121]), { let mut fields = Vec::new(); fields.push((WireText(vec![111,107]), Value::Boolean(false))); fields.push((WireText(vec![101,114,114,111,114]), { let mut fields = Vec::new(); fields.push((WireText(vec![99,111,100,101]), Value::Text(WireText(vec![108,105,118,101,115,104,97,114,101,47,114,101,97,100,45,111,110,108,121])))); fields.push((WireText(vec![109,101,115,115,97,103,101]), template(vec![WireText(vec![108,105,118,101,115,104,97,114,101,58,32]), text(Value::Text(WireText(arg0.to_vec())))?, WireText(vec![32,105,115,32,110,111,116,32,114,101,97,100,97,98,108,101,32,116,104,114,111,117,103,104,32,97,32,115,104,97,114,101])]))); fields.push((WireText(vec![100,101,116,97,105,108,115]), { let mut fields = Vec::new(); record(fields) })); record(fields) })); record(fields) })); record(fields) });
    })()?;
    Ok(result)
 }
