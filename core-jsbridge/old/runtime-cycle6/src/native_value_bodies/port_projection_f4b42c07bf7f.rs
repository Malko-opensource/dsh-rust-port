#![allow(non_snake_case,unused_parens,unused_variables)]
use super::*;

pub fn f_usageOutputTokens(value: Option<JsonRef<'_>>) -> Result<Projection<'_>, PredicateError> {
    if (!(kind_in(value, 98)) || kind_in(value, 2)) { return Ok(Projection::Null); }
    let slot_0 = field(value, "outputTokens", &[111, 117, 116, 112, 117, 116, 84, 111, 107, 101, 110, 115]);
    Ok(if ((kind_in(slot_0, 8) && slot_0.and_then(JsonRef::number).is_some_and(|n| n.is_finite())) && ((slot_0.and_then(JsonRef::number).expect("numeric guard")) >= (0f64))) { borrowed(slot_0) } else { Projection::Null })
}
