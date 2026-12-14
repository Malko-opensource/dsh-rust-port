#![allow(non_snake_case, unused_parens, unused_variables, unused_mut, clippy::needless_return)]
use super::*;

pub fn f_catalogModelInfo(arg0: &[u16], arg1: &Value, arg2: &Value) -> Result<Value, EvaluationError> {
    let result = (|| -> Result<Value, EvaluationError> {
        return Ok({ let mut fields = Vec::new(); fields.push((WireText(vec![112,114,111,118,105,100,101,114]), Value::Text(WireText(arg0.to_vec())))); fields.push((WireText(vec![105,100]), get(arg1.clone(), WireText(vec![105,100]))?)); fields.push((WireText(vec![110,97,109,101]), { let left = get(arg1.clone(), WireText(vec![110,97,109,101]))?; if nullish(&left) { get(arg1.clone(), WireText(vec![105,100]))? } else { left } })); spread(&mut fields, if truth(&Value::Boolean(equal(&(get(arg1.clone(), WireText(vec![100,101,115,99,114,105,112,116,105,111,110]))?), &(Value::Undefined)))) { { let mut fields = Vec::new(); record(fields) } } else { { let mut fields = Vec::new(); fields.push((WireText(vec![100,101,115,99,114,105,112,116,105,111,110]), get(arg1.clone(), WireText(vec![100,101,115,99,114,105,112,116,105,111,110]))?)); record(fields) } })?; fields.push((WireText(vec![105,110,112,117,116,77,111,100,97,108,105,116,105,101,115]), { let left = get(arg1.clone(), WireText(vec![105,110,112,117,116,77,111,100,97,108,105,116,105,101,115]))?; if nullish(&left) { array(vec![MaybeMissing::Present(Value::Text(WireText(vec![116,101,120,116])))]) } else { left } })); spread(&mut fields, if truth(&Value::Boolean(equal(&(arg2.clone()), &(Value::Undefined)))) { { let mut fields = Vec::new(); record(fields) } } else { { let mut fields = Vec::new(); fields.push((WireText(vec![98,97,100,103,101]), arg2.clone())); record(fields) } })?; record(fields) });
    })()?;
    Ok(result)
 }
