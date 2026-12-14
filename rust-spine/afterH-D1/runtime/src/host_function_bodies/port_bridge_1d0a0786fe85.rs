#![allow(non_snake_case, unused_parens, unused_variables, unused_mut, clippy::needless_return)]
use super::*;

pub fn f_createClientRealmBridge(arg0: &Value, arg1: &Value, arg2: &Value) -> Result<Value, EvaluationError> {
    let result = (|| -> Result<Value, EvaluationError> {
        return Ok({ let mut fields = Vec::new(); fields.push((WireText(vec![116,97,114,103,101,116]), arg0.clone())); fields.push((WireText(vec![114,117,110,116,105,109,101]), arg1.clone())); fields.push((WireText(vec![115,111,117,114,99,101,115]), arg2.clone())); record(fields) });
    })()?;
    Ok(result)
 }
