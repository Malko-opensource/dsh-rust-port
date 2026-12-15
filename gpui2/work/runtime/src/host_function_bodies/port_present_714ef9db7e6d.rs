#![allow(non_snake_case, unused_parens, unused_variables, unused_mut, clippy::needless_return)]
use super::*;

pub fn f_presentInspectCall(arg0: &Value) -> Result<Value, EvaluationError> {
    let result = (|| -> Result<Value, EvaluationError> {
        return Ok({ let mut fields = Vec::new(); fields.push((WireText(vec![99,97,114,100]), Value::Text(WireText(vec![103,101,110,101,114,105,99])))); fields.push((WireText(vec![107,105,110,100]), Value::Text(WireText(vec![114,101,97,100])))); fields.push((WireText(vec![116,105,116,108,101]), if truth(&Value::Boolean(equal(&(get(arg0.clone(), WireText(vec![113,117,101,114,121]))?), &(Value::Undefined)))) { Value::Text(WireText(vec![76,105,115,116,32,67,111,114,100,105,115,32,73,110,115,112,101,99,116,32,80,114,111,118,105,100,101,114,115])) } else { template(vec![WireText(vec![81,117,101,114,121,32,67,111,114,100,105,115,32]), text(get(get(arg0.clone(), WireText(vec![113,117,101,114,121]))?, WireText(vec![112,108,97,116,102,111,114,109]))?)?, WireText(vec![32]), text(get(get(arg0.clone(), WireText(vec![113,117,101,114,121]))?, WireText(vec![112,114,111,118,105,100,101,114]))?)?, WireText(vec![46]), text(get(get(arg0.clone(), WireText(vec![113,117,101,114,121]))?, WireText(vec![109,101,116,104,111,100]))?)?, WireText(vec![])]) })); record(fields) });
    })()?;
    Ok(result)
 }
