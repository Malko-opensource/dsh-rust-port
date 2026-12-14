#![allow(non_snake_case, unused_parens, unused_variables, unused_mut, clippy::needless_return)]
use super::*;

pub fn f_resolveDesktopQuitPrompt(arg0: &Value) -> Result<Value, EvaluationError> {
    let result = (|| -> Result<Value, EvaluationError> {
        if truth(&(Value::Boolean(equal(&(arg0.clone()), &(Value::Text(WireText(vec![117,110,107,110,111,119,110]))))))) { return Ok(Value::Text(WireText(vec![113,117,105,116,65,99,116,105,118,101,84,97,115,107,115]))); }
        if truth(&({ let left = get(arg0.clone(), WireText(vec![97,99,116,105,118,101,84,97,115,107,115]))?; if truth(&left) { get(arg0.clone(), WireText(vec![115,99,104,101,100,117,108,101,100,84,97,115,107,115]))? } else { left } })) { return Ok(Value::Text(WireText(vec![113,117,105,116,65,99,116,105,118,101,65,110,100,83,99,104,101,100,117,108,101,100,84,97,115,107,115]))); }
        if truth(&(get(arg0.clone(), WireText(vec![97,99,116,105,118,101,84,97,115,107,115]))?)) { return Ok(Value::Text(WireText(vec![113,117,105,116,65,99,116,105,118,101,84,97,115,107,115]))); }
        if truth(&(get(arg0.clone(), WireText(vec![115,99,104,101,100,117,108,101,100,84,97,115,107,115]))?)) { return Ok(Value::Text(WireText(vec![113,117,105,116,83,99,104,101,100,117,108,101,100,84,97,115,107,115]))); }
        return Ok(Value::Undefined);
    })()?;
    Ok(result)
 }
