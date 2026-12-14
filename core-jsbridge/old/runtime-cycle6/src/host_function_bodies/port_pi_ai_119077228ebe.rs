#![allow(non_snake_case, unused_parens, unused_variables, unused_mut, clippy::needless_return)]
use super::*;

pub fn f_getBuiltinModels() -> Result<Value, EvaluationError> {
    let result = (|| -> Result<Value, EvaluationError> {
        return Ok(array(vec![]));
    })()?;
    Ok(result)
 }

pub fn f_getAllBuiltinModels() -> Result<Value, EvaluationError> {
    let result = (|| -> Result<Value, EvaluationError> {
        return Ok(array(vec![]));
    })()?;
    Ok(result)
 }
