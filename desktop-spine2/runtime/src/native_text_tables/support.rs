//! Live text tables and callable members within one instantiated source module.
use crate::native_callback_exception::CallbackException;
use crate::public_types::{Dictionary, MaybeMissing, Unknown};
use crate::wire::WireText;
use std::cell::RefCell;
use std::rc::Rc;

pub type Result<T> = std::result::Result<T, Error>;
pub enum Error {
    Thrown(CallbackException),
    NotCallable(WireText),
    OutsideTextDomain,
}

type Callback = dyn Fn(&Table, &[&[u16]]) -> Result<Value>;
type Getter = dyn Fn(&Table) -> Result<Value>;
type Inherited = dyn Fn(&Table, &[u16]) -> Result<Value>;

#[derive(Clone)]
pub struct Formatter(Rc<Callback>);

impl Formatter {
    pub fn new(callback: impl Fn(&Table, &[&[u16]]) -> Result<Value> + 'static) -> Self {
        Self(Rc::new(callback))
    }

    pub fn call(&self, receiver: &Table, arguments: &[&[u16]]) -> Result<Value> {
        (self.0)(receiver, arguments)
    }

    pub fn same_function(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

#[derive(Clone)]
pub enum Value {
    Text(WireText),
    Formatter(Formatter),
    /// Values supplied by native owners can also preserve an opaque JS identity.
    Other(Unknown),
}

impl Value {
    pub fn into_text(self) -> Result<WireText> {
        match self {
            Self::Text(value) | Self::Other(Unknown::Text(value)) => Ok(value),
            _ => Err(Error::OutsideTextDomain),
        }
    }
}

#[derive(Clone)]
enum Slot {
    Data(Value),
    Getter(Rc<Getter>),
}

#[derive(Clone)]
pub struct Table {
    fields: Dictionary<Slot>,
    inherited: Rc<RefCell<Option<Rc<Inherited>>>>,
}

impl Default for Table {
    fn default() -> Self {
        Self {
            fields: Dictionary::new(),
            inherited: Rc::new(RefCell::new(None)),
        }
    }
}

impl Table {
    pub fn same_object(&self, other: &Self) -> bool {
        self.fields.same_object(&other.fields)
    }

    pub fn own_keys(&self) -> Vec<WireText> {
        self.fields.readonly().keys()
    }

    pub fn set(&self, key: &[u16], value: Value) {
        self.fields.set(WireText(key.to_vec()), Slot::Data(value));
    }

    pub fn delete(&self, key: &[u16]) -> bool {
        self.fields.delete(key)
    }

    pub fn define_getter(&self, key: &[u16], getter: impl Fn(&Self) -> Result<Value> + 'static) {
        self.fields
            .set(WireText(key.to_vec()), Slot::Getter(Rc::new(getter)));
    }

    pub fn set_inherited_reader(&self, read: impl Fn(&Self, &[u16]) -> Result<Value> + 'static) {
        *self.inherited.borrow_mut() = Some(Rc::new(read));
    }

    pub fn get(&self, key: &[u16]) -> Result<Value> {
        match self.fields.get_own(key) {
            MaybeMissing::Present(Slot::Data(value)) => Ok(value),
            MaybeMissing::Present(Slot::Getter(getter)) => getter(self),
            MaybeMissing::Missing => {
                let inherited = self.inherited.borrow().clone();
                match inherited {
                    Some(read) => read(self, key),
                    None => Ok(Value::Other(Unknown::Undefined)),
                }
            }
        }
    }

    pub fn call(&self, key: &[u16], arguments: &[&[u16]], source_member: &[u16]) -> Result<Value> {
        match self.get(key)? {
            Value::Formatter(f) => f.call(self, arguments),
            Value::Other(Unknown::Function(owner)) => owner
                .downcast_ref::<Formatter>()
                .ok_or(Error::OutsideTextDomain)?
                .call(self, arguments),
            _ => {
                let mut message = source_member.to_vec();
                message.extend(" is not a function".encode_utf16());
                Err(Error::NotCallable(WireText(message)))
            }
        }
    }
}
