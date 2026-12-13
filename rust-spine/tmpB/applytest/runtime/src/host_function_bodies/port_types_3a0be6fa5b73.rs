#![allow(non_snake_case, unused_parens, unused_variables, unused_mut, clippy::needless_return)]
use super::*;

pub fn f_TeamId(arg0: &Value) -> Result<Value, EvaluationError> {
    let result = (|| -> Result<Value, EvaluationError> {
        return Ok(arg0.clone());
    })()?;
    Ok(result)
 }
