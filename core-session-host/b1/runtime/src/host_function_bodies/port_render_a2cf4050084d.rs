#![allow(non_snake_case, unused_parens, unused_variables, unused_mut, clippy::needless_return)]
use super::*;

pub fn f_renderPwshPromoted(arg0: &Value) -> Result<WireText, EvaluationError> {
    let result = (|| -> Result<Value, EvaluationError> {
        let v0 = if truth(&Value::Boolean(match (get(get(arg0.clone(), WireText(vec![111,117,116,112,117,116]))?, WireText(vec![108,101,110,103,116,104]))?, Value::Number(f64::from_bits(0x0000000000000000))) { (Value::Number(a), Value::Number(b)) => a > b, (Value::Text(a), Value::Text(b)) => a.0 > b.0, _ => return Err(EvaluationError::OutsideDomain) })) { if truth(&Value::Boolean(string(get(arg0.clone(), WireText(vec![111,117,116,112,117,116]))?)?.0.ends_with(&string(Value::Text(WireText(vec![10])))?.0))) { get(arg0.clone(), WireText(vec![111,117,116,112,117,116]))? } else { template(vec![WireText(vec![]), text(get(arg0.clone(), WireText(vec![111,117,116,112,117,116]))?)?, WireText(vec![10])]) } } else { Value::Text(WireText(vec![])) };
        return Ok(template(vec![WireText(vec![]), text(v0.clone())?, WireText(vec![91,115,116,105,108,108,32,114,117,110,110,105,110,103,32,97,102,116,101,114,32]), text(get(arg0.clone(), WireText(vec![116,105,109,101,111,117,116,77,115]))?)?, WireText(vec![109,115,59,32,109,111,118,101,100,32,116,111,32,98,97,99,107,103,114,111,117,110,100,32,106,111,98,32]), text(get(arg0.clone(), WireText(vec![106,111,98,73,100]))?)?, WireText(vec![93])]));
    })()?;
    string(result)
 }
