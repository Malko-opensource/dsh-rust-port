#![allow(non_snake_case, unused_parens, unused_variables, unused_mut, clippy::needless_return)]
use super::*;

pub fn f_failureDetails(arg0: &Value) -> Result<Value, EvaluationError> {
    let result = (|| -> Result<Value, EvaluationError> {
        return Ok(if truth(&Value::Boolean(equal(&(get(arg0.clone(), WireText(vec![101,120,105,116,67,111,100,101]))?), &(Value::Null)))) { array(vec![MaybeMissing::Present(get(arg0.clone(), WireText(vec![99,111,109,109,97,110,100]))?)]) } else { array(vec![MaybeMissing::Present(get(arg0.clone(), WireText(vec![99,111,109,109,97,110,100]))?), MaybeMissing::Present(template(vec![WireText(vec![101,120,105,116,32]), text(get(arg0.clone(), WireText(vec![101,120,105,116,67,111,100,101]))?)?, WireText(vec![])]))]) });
    })()?;
    Ok(result)
 }
