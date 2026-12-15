//! Array operations over an original dense, parsed JSON receiver with standard prototypes.
use crate::native_predicates::PredicateError;
use crate::wire::JsonKind;
use crate::wire_json::JsonRef;
use std::fmt;

#[derive(Debug, PartialEq, Eq)]
pub enum ArrayCallError {
    Read(PredicateError),
    NotCallable(&'static str),
}

impl From<PredicateError> for ArrayCallError {
    fn from(value: PredicateError) -> Self {
        Self::Read(value)
    }
}

impl fmt::Display for ArrayCallError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Read(error) => error.fmt(f),
            Self::NotCallable(callee) => write!(f, "{callee} is not a function"),
        }
    }
}
impl std::error::Error for ArrayCallError {}

pub fn items<'a>(
    receiver: Option<JsonRef<'a>>,
    method: &'static str,
    callee: &'static str,
) -> Result<impl DoubleEndedIterator<Item = JsonRef<'a>> + 'a, ArrayCallError> {
    let receiver = match receiver {
        None => Err("undefined"),
        Some(value) if value.kind() == JsonKind::Null => Err("null"),
        Some(value) => Ok(value),
    }
    .map_err(|receiver| PredicateError { receiver, property: method })?;
    receiver.items().ok_or(ArrayCallError::NotCallable(callee))
}
