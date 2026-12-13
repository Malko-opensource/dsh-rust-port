#![allow(non_snake_case,unused_parens,unused_variables)]
use super::*;

pub fn f_omission<'a>(args: &[Option<JsonRef<'a>>]) -> Result<Projection<'a>, PredicateError> {
    Ok(Projection::Object(vec![("sessionId", borrowed(required_field(required_field(args.get(0).copied().flatten(), "fullData", &[102, 117, 108, 108, 68, 97, 116, 97])?, "sessionId", &[115, 101, 115, 115, 105, 111, 110, 73, 100])?)), ("capturedThroughSeq", borrowed(required_field(required_field(args.get(0).copied().flatten(), "fullData", &[102, 117, 108, 108, 68, 97, 116, 97])?, "capturedThroughSeq", &[99, 97, 112, 116, 117, 114, 101, 100, 84, 104, 114, 111, 117, 103, 104, 83, 101, 113])?)), ("omittedMessages", borrowed(required_field(required_field(args.get(0).copied().flatten(), "stats", &[115, 116, 97, 116, 115])?, "omittedMessages", &[111, 109, 105, 116, 116, 101, 100, 77, 101, 115, 115, 97, 103, 101, 115])?)), ("omittedBytes", borrowed(required_field(required_field(args.get(0).copied().flatten(), "stats", &[115, 116, 97, 116, 115])?, "omittedBytes", &[111, 109, 105, 116, 116, 101, 100, 66, 121, 116, 101, 115])?)), ("fullSnapshot", borrowed(args.get(1).copied().flatten()))]))
}
