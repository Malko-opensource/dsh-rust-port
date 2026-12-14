#![allow(non_snake_case, unused_parens, unused_variables, unused_mut, clippy::needless_return)]
use super::*;

pub fn f_format(arg0: &Value) -> Result<WireText, EvaluationError> {
    let result = (|| -> Result<Value, EvaluationError> {
        let v0 = { let left = { let left = get(arg0.clone(), WireText(vec![100,105,114]))?; if nullish(&left) { get(arg0.clone(), WireText(vec![114,111,111,116]))? } else { left } }; if nullish(&left) { Value::Text(WireText(vec![])) } else { left } };
        let v1 = { let left = get(arg0.clone(), WireText(vec![98,97,115,101]))?; if nullish(&left) { template(vec![WireText(vec![]), text({ let left = get(arg0.clone(), WireText(vec![110,97,109,101]))?; if nullish(&left) { Value::Text(WireText(vec![])) } else { left } })?, WireText(vec![]), text({ let left = get(arg0.clone(), WireText(vec![101,120,116]))?; if nullish(&left) { Value::Text(WireText(vec![])) } else { left } })?, WireText(vec![])]) } else { left } };
        if truth(&(Value::Boolean(equal(&(v0.clone()), &(Value::Text(WireText(vec![]))))))) { return Ok(v1.clone()); }
        return Ok(if truth(&Value::Boolean(equal(&(v0.clone()), &(get(arg0.clone(), WireText(vec![114,111,111,116]))?)))) { template(vec![WireText(vec![]), text(v0.clone())?, WireText(vec![]), text(v1.clone())?, WireText(vec![])]) } else { template(vec![WireText(vec![]), text(v0.clone())?, WireText(vec![47]), text(v1.clone())?, WireText(vec![])]) });
    })()?;
    string(result)
 }
