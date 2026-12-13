#![allow(non_snake_case, unused_parens, unused_variables, unused_mut, clippy::needless_return)]
use super::*;

pub fn f_presentLspCall(arg0: &Value) -> Result<Value, EvaluationError> {
    let result = (|| -> Result<Value, EvaluationError> {
        return Ok({ let mut fields = Vec::new(); fields.push((WireText(vec![99,97,114,100]), Value::Text(WireText(vec![103,101,110,101,114,105,99])))); fields.push((WireText(vec![107,105,110,100]), Value::Text(WireText(vec![115,101,97,114,99,104])))); fields.push((WireText(vec![116,105,116,108,101]), template(vec![WireText(vec![76,83,80,32]), text(get(arg0.clone(), WireText(vec![111,112,101,114,97,116,105,111,110]))?)?, WireText(vec![32]), text(get(arg0.clone(), WireText(vec![102,105,108,101,95,112,97,116,104]))?)?, WireText(vec![58]), text(get(arg0.clone(), WireText(vec![108,105,110,101]))?)?, WireText(vec![58]), text(get(arg0.clone(), WireText(vec![99,104,97,114,97,99,116,101,114]))?)?, WireText(vec![])]))); fields.push((WireText(vec![108,111,99,97,116,105,111,110,115]), array(vec![MaybeMissing::Present({ let mut fields = Vec::new(); fields.push((WireText(vec![112,97,116,104]), get(arg0.clone(), WireText(vec![102,105,108,101,95,112,97,116,104]))?)); fields.push((WireText(vec![108,105,110,101]), get(arg0.clone(), WireText(vec![108,105,110,101]))?)); record(fields) })]))); record(fields) });
    })()?;
    Ok(result)
 }
