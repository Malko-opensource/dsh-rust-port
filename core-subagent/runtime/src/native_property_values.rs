//! Property observations supplied by the owner of a Host object or function.
use crate::native_callback_exception::CallbackException;
use crate::public_types::Unknown;
use crate::wire::WireText;
use std::marker::PhantomData;
use std::rc::Rc;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PropertyKey<'a> {
    Text(&'a [u16]),
    RegisteredSymbol(&'a [u16]),
}
type Getter = dyn Fn(PropertyKey<'_>) -> Result<PropertyValue, CallbackException>;

#[derive(Clone)]
pub struct PropertyValue(Repr);
#[derive(Clone)]
enum Repr {
    Primitive(Unknown),
    Reference { callable: bool, get: Rc<Getter> },
}

impl PropertyValue {
    pub fn primitive(value: Unknown) -> Option<Self> {
        (!matches!(value, Unknown::Object(_) | Unknown::Function(_)))
            .then(|| Self(Repr::Primitive(value)))
    }
    pub fn undefined() -> Self {
        Self(Repr::Primitive(Unknown::Undefined))
    }
    pub fn null() -> Self {
        Self(Repr::Primitive(Unknown::Null))
    }
    pub fn boolean(value: bool) -> Self {
        Self(Repr::Primitive(Unknown::Boolean(value)))
    }
    pub fn text(value: WireText) -> Self {
        Self(Repr::Primitive(Unknown::Text(value)))
    }
    pub fn reference(
        callable: bool,
        get: impl Fn(PropertyKey<'_>) -> Result<Self, CallbackException> + 'static,
    ) -> Self {
        Self(Repr::Reference {
            callable,
            get: Rc::new(get),
        })
    }
    pub fn getter(&self) -> Option<&Getter> {
        match &self.0 {
            Repr::Reference { get, .. } => Some(get.as_ref()),
            _ => None,
        }
    }
    pub fn is_null(&self) -> bool {
        matches!(self.0, Repr::Primitive(Unknown::Null))
    }
    pub fn is_boolean(&self, expected: bool) -> bool {
        matches!(self.0, Repr::Primitive(Unknown::Boolean(b)) if b==expected)
    }
    pub fn js_typeof(&self) -> &'static str {
        match &self.0 {
            Repr::Reference { callable: true, .. } => "function",
            Repr::Reference {
                callable: false, ..
            }
            | Repr::Primitive(Unknown::Null) => "object",
            Repr::Primitive(v) => match v {
                Unknown::Undefined => "undefined",
                Unknown::Boolean(_) => "boolean",
                Unknown::Number(_) => "number",
                Unknown::Text(_) => "string",
                Unknown::BigInt(_) => "bigint",
                Unknown::Symbol(_) => "symbol",
                Unknown::Object(_) | Unknown::Function(_) | Unknown::Null => {
                    unreachable!("primitive constructor")
                }
            },
        }
    }
}

/// The source predicate narrowed this same value; obtaining the witness never
/// serializes it or invokes any additional property getter.
pub struct Guarded<'a, T> {
    value: &'a PropertyValue,
    marker: PhantomData<fn() -> T>,
}
impl<'a, T> Guarded<'a, T> {
    pub fn check(
        value: &'a PropertyValue,
        predicate: impl FnOnce(&PropertyValue) -> Result<bool, CallbackException>,
    ) -> Result<Option<Self>, CallbackException> {
        Ok(predicate(value)?.then_some(Self {
            value,
            marker: PhantomData,
        }))
    }
    pub fn value(&self) -> &'a PropertyValue {
        self.value
    }
}

/// A source array or entry cannot be represented by the plain-data traversal.
#[derive(Debug, PartialEq, Eq)]
pub enum RowInputError {
    ExpectedArray,
    ExpectedRecord,
    CyclicGroup,
}

pub fn flatten_rows(
    rows: &crate::data_values::Value,
    flag: &[u16],
    children: &[u16],
) -> Result<crate::data_values::Value, RowInputError> {
    use crate::data_values::Value;
    use std::cell::RefCell;
    use std::collections::HashSet;
    fn truth(value: &Value) -> bool {
        match value {
            Value::Null => false,
            Value::Bool(v) => *v,
            Value::Text(v) => !v.is_empty(),
            Value::Number(v) => *v != 0.0 && !v.is_nan(),
            Value::Array(_) | Value::Object(_) => true,
        }
    }
    let Value::Array(root) = rows else {
        return Err(RowInputError::ExpectedArray);
    };
    let mut pending = vec![(root.clone(), 0, root.borrow().len())];
    let mut active = HashSet::from([Rc::as_ptr(root)]);
    let mut out = Vec::new();
    while let Some((arr, position, length)) = pending.last_mut() {
        if *position == *length {
            active.remove(&Rc::as_ptr(arr));
            pending.pop();
            continue;
        }
        let row = arr.borrow()[*position].clone();
        *position += 1;
        let Value::Object(object) = &row else {
            return Err(RowInputError::ExpectedRecord);
        };
        let nested = {
            let data = object.borrow();
            if data.get(flag).is_some_and(truth) {
                match data.get(children) {
                    Some(Value::Array(a)) => Some(a.clone()),
                    _ => None,
                }
            } else {
                None
            }
        };
        out.push(row);
        if let Some(a) = nested {
            if !active.insert(Rc::as_ptr(&a)) {
                return Err(RowInputError::CyclicGroup);
            }
            let length = a.borrow().len();
            pending.push((a, 0, length));
        }
    }
    Ok(Value::Array(Rc::new(RefCell::new(out))))
}
