#![allow(non_snake_case, unused_parens, unused_variables, unused_mut, clippy::needless_return)]
use super::*;

pub fn f_registryArguments(arg0: &Value) -> Result<Value, EvaluationError> {
    let result = (|| -> Result<Value, EvaluationError> {
        return Ok(if truth(&Value::Boolean(equal(&(arg0.clone()), &(Value::Null)))) { array(vec![]) } else { array(vec![MaybeMissing::Present(template(vec![WireText(vec![45,45,114,101,103,105,115,116,114,121,61]), text(arg0.clone())?, WireText(vec![])]))]) });
    })()?;
    Ok(result)
 }
