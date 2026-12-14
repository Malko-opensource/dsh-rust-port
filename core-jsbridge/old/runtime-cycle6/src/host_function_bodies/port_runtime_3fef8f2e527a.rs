#![allow(non_snake_case, unused_parens, unused_variables, unused_mut, clippy::needless_return)]
use super::*;

pub fn f_runtimeBridgeCapability(arg0: &[u16]) -> Result<Value, EvaluationError> {
    let result = (|| -> Result<Value, EvaluationError> {
        return Ok(Value::Undefined);
    })()?;
    Ok(result)
 }
