#![allow(non_snake_case,unused_parens,unused_variables)]
use super::*;

pub fn f_refused<'a>(args: &[Option<JsonRef<'a>>]) -> Result<Projection<'a>, PredicateError> {
    Ok(Projection::Object(vec![("status", Projection::Text(&[114, 101, 102, 117, 115, 101, 100])), ("problem", borrowed(args.get(0).copied().flatten())), ("reason", borrowed(args.get(1).copied().flatten()))]))
}
