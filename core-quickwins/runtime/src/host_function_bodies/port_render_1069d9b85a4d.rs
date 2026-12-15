#![allow(non_snake_case, unused_parens, unused_variables, unused_mut, clippy::needless_return)]
use super::*;

pub fn f_renderSendRead(arg0: &Value) -> Result<WireText, EvaluationError> {
    let result = (|| -> Result<Value, EvaluationError> {
        let v0 = if truth(&{ let left = Value::Boolean(string(get(arg0.clone(), WireText(vec![100,101,108,116,97]))?)?.0.ends_with(&string(Value::Text(WireText(vec![10])))?.0)); if !truth(&left) { Value::Boolean(equal(&(get(get(arg0.clone(), WireText(vec![100,101,108,116,97]))?, WireText(vec![108,101,110,103,116,104]))?), &(Value::Number(f64::from_bits(0x0000000000000000))))) } else { left } }) { Value::Text(WireText(vec![])) } else { Value::Text(WireText(vec![10])) };
        return Ok(template(vec![WireText(vec![]), text(get(arg0.clone(), WireText(vec![100,101,108,116,97]))?)?, WireText(vec![]), text(if truth(&get(arg0.clone(), WireText(vec![116,114,117,110,99,97,116,101,100]))?) { template(vec![WireText(vec![]), text(v0.clone())?, WireText(vec![91,111,117,116,112,117,116,32,116,114,117,110,99,97,116,101,100,93])]) } else { Value::Text(WireText(vec![])) })?, WireText(vec![])]));
    })()?;
    string(result)
 }
