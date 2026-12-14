#![allow(non_snake_case, unused_parens, unused_variables, unused_mut, clippy::needless_return)]
use super::*;

pub fn f_joinAgentPath(arg0: &Value, arg1: &Value) -> Result<Value, EvaluationError> {
    let result = (|| -> Result<Value, EvaluationError> {
        if truth(&({ let left = Value::Boolean(equal(&(arg0.clone()), &(Value::Undefined))); if !truth(&left) { Value::Boolean(equal(&(arg1.clone()), &(Value::Undefined))) } else { left } })) { return Ok(Value::Undefined); }
        return Ok(if truth(&Value::Boolean(equal(&(arg0.clone()), &(Value::Text(WireText(vec![])))))) { arg1.clone() } else { template(vec![WireText(vec![]), text(arg0.clone())?, WireText(vec![47]), text(arg1.clone())?, WireText(vec![])]) });
    })()?;
    Ok(result)
 }

pub fn f_agentAddress(arg0: &Value, arg1: &[u16]) -> Result<WireText, EvaluationError> {
    let result = (|| -> Result<Value, EvaluationError> {
        if truth(&(Value::Boolean(equal(&(arg0.clone()), &(Value::Text(WireText(vec![]))))))) { return Ok(Value::Text(WireText(vec![108,101,97,100]))); }
        return Ok({ let left = arg0.clone(); if nullish(&left) { Value::Text(WireText(arg1.to_vec())) } else { left } });
    })()?;
    string(result)
 }
