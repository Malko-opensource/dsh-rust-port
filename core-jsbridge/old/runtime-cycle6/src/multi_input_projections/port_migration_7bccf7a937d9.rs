#![allow(non_snake_case,unused_parens,unused_variables)]
use super::*;

pub fn f_attemptGroup<'a>(args: &[Option<JsonRef<'a>>]) -> Result<Projection<'a>, PredicateError> {
    Ok(Projection::Object(vec![("turn", borrowed(args.get(0).copied().flatten())), ("step", borrowed(args.get(1).copied().flatten())), ("spans", Projection::Array(vec![])), ("stream", Projection::Array(vec![])), ("chunkCount", Projection::Number(0f64)), ("terminal", Projection::Bool(false))]))
}
