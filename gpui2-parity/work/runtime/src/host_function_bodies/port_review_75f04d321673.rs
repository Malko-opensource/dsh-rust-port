#![allow(non_snake_case, unused_parens, unused_variables, unused_mut, clippy::needless_return)]
use super::*;

pub fn f_draftCommentId(arg0: f64) -> Result<Value, EvaluationError> {
    let result = (|| -> Result<Value, EvaluationError> {
        return Ok(template(vec![WireText(vec![]), text(Value::Text(WireText(vec![100,114,97,102,116,45])))?, WireText(vec![]), text(Value::Number(arg0))?, WireText(vec![])]));
    })()?;
    Ok(result)
 }
