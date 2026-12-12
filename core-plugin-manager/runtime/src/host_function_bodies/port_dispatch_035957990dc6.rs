#![allow(non_snake_case, unused_parens, unused_variables, unused_mut, clippy::needless_return)]
use super::*;

pub fn f_assembleContextFor(arg0: &Value, arg1: &Value) -> Result<Value, EvaluationError> {
    let result = (|| -> Result<Value, EvaluationError> {
        return Ok({ let mut fields = Vec::new(); fields.push((WireText(vec![97,103,101,110,116]), arg0.clone())); fields.push((WireText(vec![115,101,115,115,105,111,110]), get(arg0.clone(), WireText(vec![115,101,115,115,105,111,110]))?)); fields.push((WireText(vec![115,99,111,112,101]), arg0.clone())); spread(&mut fields, if truth(&Value::Boolean(equal(&(arg1.clone()), &(Value::Undefined)))) { { let mut fields = Vec::new(); record(fields) } } else { { let mut fields = Vec::new(); fields.push((WireText(vec![115,105,103,110,97,108]), arg1.clone())); record(fields) } })?; record(fields) });
    })()?;
    Ok(result)
 }
