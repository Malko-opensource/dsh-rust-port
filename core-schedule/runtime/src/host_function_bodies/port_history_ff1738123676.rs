#![allow(non_snake_case, unused_parens, unused_variables, unused_mut, clippy::needless_return)]
use super::*;

pub fn f_addressId(arg0: &Value) -> Result<Value, EvaluationError> {
    let result = (|| -> Result<Value, EvaluationError> {
        return Ok(if truth(&Value::Boolean(equal(&(get(arg0.clone(), WireText(vec![107,105,110,100]))?), &(Value::Text(WireText(vec![115,101,115,115,105,111,110])))))) { get(arg0.clone(), WireText(vec![115,101,115,115,105,111,110,73,100]))? } else { get(arg0.clone(), WireText(vec![99,104,105,108,100,83,101,115,115,105,111,110,73,100]))? });
    })()?;
    Ok(result)
 }

pub fn f_entryFor(arg0: &Value) -> Result<Value, EvaluationError> {
    let result = (|| -> Result<Value, EvaluationError> {
        return Ok({ let mut fields = Vec::new(); fields.push((WireText(vec![116,121,112,101]), Value::Text(WireText(vec![101,118,101,110,116])))); fields.push((WireText(vec![101,118,101,110,116]), arg0.clone())); record(fields) });
    })()?;
    Ok(result)
 }
