#![allow(non_snake_case, unused_parens, unused_variables, unused_mut, clippy::needless_return)]
use super::*;

pub fn f_resolveTelemetryPatch(arg0: &Value, arg1: bool) -> Result<Value, EvaluationError> {
    let result = (|| -> Result<Value, EvaluationError> {
        if truth(&({ let left = Value::Boolean(equal(&({ let left = arg0.clone(); if nullish(&left) { Value::Text(WireText(vec![])) } else { left } }), &(Value::Text(WireText(vec![]))))); if !truth(&left) { Value::Boolean(!truth(&Value::Boolean(arg1))) } else { left } })) { return Ok(Value::Undefined); }
        return Ok({ let mut fields = Vec::new(); fields.push((WireText(vec![105,100]), Value::Text(WireText(vec![115,101,115,115,105,111,110,45,116,101,108,101,109,101,116,114,121,45,111,116,101,108])))); fields.push((WireText(vec![100,105,115,97,98,108,101,100]), Value::Boolean(true))); record(fields) });
    })()?;
    Ok(result)
 }
