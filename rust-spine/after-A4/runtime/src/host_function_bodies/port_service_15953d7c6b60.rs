#![allow(non_snake_case, unused_parens, unused_variables, unused_mut, clippy::needless_return)]
use super::*;

pub fn f_typertEndpoint(arg0: &Value) -> Result<WireText, EvaluationError> {
    let result = (|| -> Result<Value, EvaluationError> {
        return Ok(template(vec![WireText(vec![]), text(get(arg0.clone(), WireText(vec![110,97,109,101,115,112,97,99,101]))?)?, WireText(vec![47]), text(get(arg0.clone(), WireText(vec![109,101,116,104,111,100]))?)?, WireText(vec![])]));
    })()?;
    string(result)
 }
