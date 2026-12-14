#![allow(non_snake_case, unused_parens, unused_variables, unused_mut, clippy::needless_return)]
use super::*;

pub fn f_statusLine(arg0: &Value) -> Result<WireText, EvaluationError> {
    let result = (|| -> Result<Value, EvaluationError> {
        return Ok(if truth(&Value::Boolean(!equal(&(get(arg0.clone(), WireText(vec![100,101,116,97,105,108]))?), &(Value::Undefined)))) { template(vec![WireText(vec![91,115,116,97,116,117,115,58,32]), text(get(arg0.clone(), WireText(vec![115,116,97,116,117,115]))?)?, WireText(vec![44,32]), text(get(arg0.clone(), WireText(vec![100,101,116,97,105,108]))?)?, WireText(vec![93])]) } else { template(vec![WireText(vec![91,115,116,97,116,117,115,58,32]), text(get(arg0.clone(), WireText(vec![115,116,97,116,117,115]))?)?, WireText(vec![93])]) });
    })()?;
    string(result)
 }
