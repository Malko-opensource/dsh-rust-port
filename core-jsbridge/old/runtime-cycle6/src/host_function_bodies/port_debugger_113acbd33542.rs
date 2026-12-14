#![allow(non_snake_case, unused_parens, unused_variables, unused_mut, clippy::needless_return)]
use super::*;

pub fn f_clientDebuggerCapability() -> Result<Value, EvaluationError> {
    let result = (|| -> Result<Value, EvaluationError> {
        return Ok({ let mut fields = Vec::new(); fields.push((WireText(vec![115,116,97,116,101]), Value::Text(WireText(vec![117,110,115,117,112,112,111,114,116,101,100])))); fields.push((WireText(vec![114,101,97,115,111,110]), Value::Text(WireText(vec![67,108,105,101,110,116,32,110,97,116,105,118,101,32,100,101,98,117,103,103,105,110,103,32,105,115,32,117,110,97,118,97,105,108,97,98,108,101])))); record(fields) });
    })()?;
    Ok(result)
 }
