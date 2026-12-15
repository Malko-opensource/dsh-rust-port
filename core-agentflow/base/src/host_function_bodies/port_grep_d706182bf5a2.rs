#![allow(non_snake_case, unused_parens, unused_variables, unused_mut, clippy::needless_return)]
use super::*;

pub fn f_presentGrepCall(arg0: &Value) -> Result<Value, EvaluationError> {
    let result = (|| -> Result<Value, EvaluationError> {
        let v0 = if truth(&Value::Boolean(!equal(&(get(arg0.clone(), WireText(vec![112,97,116,104]))?), &(Value::Undefined)))) { template(vec![WireText(vec![32,105,110,32]), text(get(arg0.clone(), WireText(vec![112,97,116,104]))?)?, WireText(vec![])]) } else { Value::Text(WireText(vec![])) };
        let v1 = if truth(&{ let left = Value::Boolean(!equal(&(get(arg0.clone(), WireText(vec![105,110,99,108,117,100,101]))?), &(Value::Undefined))); if truth(&left) { Value::Boolean(!equal(&(get(arg0.clone(), WireText(vec![105,110,99,108,117,100,101]))?), &(Value::Text(WireText(vec![]))))) } else { left } }) { template(vec![WireText(vec![32,40]), text(get(arg0.clone(), WireText(vec![105,110,99,108,117,100,101]))?)?, WireText(vec![41])]) } else { Value::Text(WireText(vec![])) };
        return Ok({ let mut fields = Vec::new(); fields.push((WireText(vec![99,97,114,100]), Value::Text(WireText(vec![103,101,110,101,114,105,99])))); fields.push((WireText(vec![116,105,116,108,101]), template(vec![WireText(vec![71,114,101,112,32]), text(get(arg0.clone(), WireText(vec![112,97,116,116,101,114,110]))?)?, WireText(vec![]), text(v0.clone())?, WireText(vec![]), text(v1.clone())?, WireText(vec![])]))); fields.push((WireText(vec![107,105,110,100]), Value::Text(WireText(vec![115,101,97,114,99,104])))); fields.push((WireText(vec![114,97,119,73,110,112,117,116]), get(arg0.clone(), WireText(vec![112,97,116,116,101,114,110]))?)); record(fields) });
    })()?;
    Ok(result)
 }
