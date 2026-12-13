#![allow(non_snake_case, unused_parens, unused_variables, unused_mut, clippy::needless_return)]
use super::*;

pub fn f_snapshotSubagentDescriptor(arg0: &Value) -> Result<Value, EvaluationError> {
    let result = (|| -> Result<Value, EvaluationError> {
        return Ok({ let mut fields = Vec::new(); fields.push((WireText(vec![118,101,114,115,105,111,110]), Value::Number(f64::from_bits(0x4008000000000000)))); fields.push((WireText(vec![109,111,100,101]), get(arg0.clone(), WireText(vec![109,111,100,101]))?)); fields.push((WireText(vec![112,114,111,118,105,100,101,114]), get(arg0.clone(), WireText(vec![112,114,111,118,105,100,101,114]))?)); fields.push((WireText(vec![108,97,98,101,108]), get(arg0.clone(), WireText(vec![108,97,98,101,108]))?)); record(fields) });
    })()?;
    Ok(result)
 }
