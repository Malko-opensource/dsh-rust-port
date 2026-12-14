#![allow(non_snake_case, unused_parens, unused_variables, unused_mut, clippy::needless_return)]
use super::*;

pub fn f_childCatalogSubject(arg0: &Value) -> Result<WireText, EvaluationError> {
    let result = (|| -> Result<Value, EvaluationError> {
        return Ok(template(vec![WireText(vec![83,101,115,115,105,111,110,32]), text(get(arg0.clone(), WireText(vec![99,104,105,108,100,73,100]))?)?, WireText(vec![]), text(if truth(&Value::Boolean(equal(&(type_name(&get(arg0.clone(), WireText(vec![115,111,117,114,99,101,80,97,116,104]))?)), &(Value::Text(WireText(vec![115,116,114,105,110,103])))))) { template(vec![WireText(vec![32,40,114,97,119,32,108,111,103,58,32]), text(get(arg0.clone(), WireText(vec![115,111,117,114,99,101,80,97,116,104]))?)?, WireText(vec![41])]) } else { Value::Text(WireText(vec![])) })?, WireText(vec![])]));
    })()?;
    string(result)
 }
