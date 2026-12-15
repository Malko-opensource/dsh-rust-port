#![allow(non_snake_case, unused_parens, unused_variables, unused_mut, clippy::needless_return)]
use super::*;

pub fn f_viewerRequestFields(arg0: &Value) -> Result<Value, EvaluationError> {
    let result = (|| -> Result<Value, EvaluationError> {
        if truth(&({ let left = Value::Boolean(!equal(&(type_name(&arg0.clone())), &(Value::Text(WireText(vec![111,98,106,101,99,116]))))); if !truth(&left) { Value::Boolean(equal(&(arg0.clone()), &(Value::Null))) } else { left } })) { return Ok({ let mut fields = Vec::new(); fields.push((WireText(vec![111,112]), Value::Text(WireText(vec![117,110,107,110,111,119,110])))); fields.push((WireText(vec![115,116,114,101,97,109,73,100]), Value::Text(WireText(vec![45])))); record(fields) }); }
        let v0 = arg0.clone();
        return Ok({ let mut fields = Vec::new(); fields.push((WireText(vec![111,112]), if truth(&Value::Boolean(equal(&(type_name(&get(v0.clone(), WireText(vec![111,112]))?)), &(Value::Text(WireText(vec![115,116,114,105,110,103])))))) { get(v0.clone(), WireText(vec![111,112]))? } else { Value::Text(WireText(vec![117,110,107,110,111,119,110])) })); fields.push((WireText(vec![115,116,114,101,97,109,73,100]), if truth(&Value::Boolean(equal(&(type_name(&get(v0.clone(), WireText(vec![105,100]))?)), &(Value::Text(WireText(vec![110,117,109,98,101,114])))))) { Value::Text(text(get(v0.clone(), WireText(vec![105,100]))?)?) } else { Value::Text(WireText(vec![45])) })); record(fields) });
    })()?;
    Ok(result)
 }
