#![allow(non_snake_case, unused_parens, unused_variables, unused_mut, clippy::needless_return)]
use super::*;

pub fn f_emptyDraft() -> Result<Value, EvaluationError> {
    let result = (|| -> Result<Value, EvaluationError> {
        return Ok({ let mut fields = Vec::new(); fields.push((WireText(vec![110,97,109,101]), Value::Text(WireText(vec![])))); fields.push((WireText(vec![116,114,97,110,115,112,111,114,116]), Value::Text(WireText(vec![115,116,114,101,97,109,97,98,108,101,45,104,116,116,112])))); fields.push((WireText(vec![117,114,108]), Value::Text(WireText(vec![])))); fields.push((WireText(vec![104,101,97,100,101,114,115]), array(vec![]))); fields.push((WireText(vec![99,111,109,109,97,110,100]), Value::Text(WireText(vec![])))); fields.push((WireText(vec![97,114,103,115]), array(vec![]))); fields.push((WireText(vec![101,110,118]), array(vec![]))); fields.push((WireText(vec![99,119,100]), Value::Text(WireText(vec![])))); fields.push((WireText(vec![97,117,116,104]), Value::Text(WireText(vec![110,111,110,101])))); fields.push((WireText(vec![116,111,107,101,110]), Value::Text(WireText(vec![])))); fields.push((WireText(vec![99,108,105,101,110,116,73,100]), Value::Text(WireText(vec![])))); fields.push((WireText(vec![115,99,111,112,101]), Value::Text(WireText(vec![])))); record(fields) });
    })()?;
    Ok(result)
 }
