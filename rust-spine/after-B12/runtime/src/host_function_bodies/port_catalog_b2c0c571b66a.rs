#![allow(non_snake_case, unused_parens, unused_variables, unused_mut, clippy::needless_return)]
use super::*;

pub fn f_bundleCatalogEntry(arg0: &Value) -> Result<Value, EvaluationError> {
    let result = (|| -> Result<Value, EvaluationError> {
        let v0 = { let left = { let receiver = get(arg0.clone(), WireText(vec![109,101,116,97]))?; if nullish(&receiver) { Value::Undefined } else { get(receiver, WireText(vec![116,105,116,108,101]))? } }; if nullish(&left) { get(arg0.clone(), WireText(vec![110,97,109,101]))? } else { left } };
        let v1 = { let left = { let left = { let receiver = get(arg0.clone(), WireText(vec![109,101,116,97]))?; if nullish(&receiver) { Value::Undefined } else { get(receiver, WireText(vec![100,101,115,99,114,105,112,116,105,111,110]))? } }; if nullish(&left) { get(arg0.clone(), WireText(vec![100,101,115,99,114,105,112,116,105,111,110]))? } else { left } }; if nullish(&left) { Value::Text(WireText(vec![])) } else { left } };
        return Ok({ let mut fields = Vec::new(); fields.push((WireText(vec![110,97,109,101]), get(arg0.clone(), WireText(vec![110,97,109,101]))?)); fields.push((WireText(vec![116,105,116,108,101]), if truth(&Value::Boolean(equal(&(type_name(&v0.clone())), &(Value::Text(WireText(vec![115,116,114,105,110,103])))))) { v0.clone() } else { get(v0.clone(), WireText(vec![101,110]))? })); fields.push((WireText(vec![100,101,115,99,114,105,112,116,105,111,110]), if truth(&Value::Boolean(equal(&(type_name(&v1.clone())), &(Value::Text(WireText(vec![115,116,114,105,110,103])))))) { v1.clone() } else { get(v1.clone(), WireText(vec![101,110]))? })); fields.push((WireText(vec![101,110,97,98,108,101,100]), get(arg0.clone(), WireText(vec![101,110,97,98,108,101,100]))?)); record(fields) });
    })()?;
    Ok(result)
 }
