#![allow(non_snake_case, unused_parens, unused_variables, unused_mut, clippy::needless_return)]
use super::*;

pub fn f_shareViewerPrincipal(arg0: &[u16], arg1: &Value) -> Result<Value, EvaluationError> {
    let result = (|| -> Result<Value, EvaluationError> {
        return Ok({ let mut fields = Vec::new(); fields.push((WireText(vec![107,105,110,100]), Value::Text(WireText(vec![115,104,97,114,101,45,118,105,101,119,101,114])))); fields.push((WireText(vec![115,104,97,114,101,73,100]), Value::Text(WireText(arg0.to_vec())))); fields.push((WireText(vec![97,99,116,111,114]), { let mut fields = Vec::new(); fields.push((WireText(vec![112,114,111,118,105,100,101,114,73,100]), get(arg1.clone(), WireText(vec![112,114,111,118,105,100,101,114,73,100]))?)); fields.push((WireText(vec![116,101,110,97,110,116,73,100]), get(arg1.clone(), WireText(vec![116,101,110,97,110,116,73,100]))?)); fields.push((WireText(vec![115,117,98,106,101,99,116,73,100]), get(arg1.clone(), WireText(vec![115,117,98,106,101,99,116,73,100]))?)); spread(&mut fields, if truth(&Value::Boolean(equal(&(get(arg1.clone(), WireText(vec![100,105,115,112,108,97,121,78,97,109,101]))?), &(Value::Undefined)))) { { let mut fields = Vec::new(); record(fields) } } else { { let mut fields = Vec::new(); fields.push((WireText(vec![100,105,115,112,108,97,121,78,97,109,101]), get(arg1.clone(), WireText(vec![100,105,115,112,108,97,121,78,97,109,101]))?)); record(fields) } })?; record(fields) })); record(fields) });
    })()?;
    Ok(result)
 }
