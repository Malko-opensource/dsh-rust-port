#![allow(non_snake_case, unused_parens, unused_variables, unused_mut, clippy::needless_return)]
use super::*;

pub fn f_textOnlyImageText(arg0: &Value) -> Result<WireText, EvaluationError> {
    let result = (|| -> Result<Value, EvaluationError> {
        let v0 = Value::Text(WireText(crate::scalar_ops::slice(&string(Value::Text(text(get(arg0.clone(), WireText(vec![97,116,116,97,99,104,109,101,110,116,73,100]))?)?))?.0, numeric(get(Value::Text(WireText(vec![115,104,97,50,53,54,58])), WireText(vec![108,101,110,103,116,104]))?)?, Some(numeric(concatenate(get(Value::Text(WireText(vec![115,104,97,50,53,54,58])), WireText(vec![108,101,110,103,116,104]))?, Value::Number(f64::from_bits(0x4020000000000000)))?)?)).to_vec()));
        return Ok(template(vec![WireText(vec![91,105,109,97,103,101,32,111,109,105,116,116,101,100,32,98,101,99,97,117,115,101,32,116,104,105,115,32,109,111,100,101,108,32,97,99,99,101,112,116,115,32,116,101,120,116,32,111,110,108,121,59,32,97,116,116,97,99,104,109,101,110,116,32,115,104,97,50,53,54,58]), text(v0.clone())?, WireText(vec![93])]));
    })()?;
    string(result)
 }
