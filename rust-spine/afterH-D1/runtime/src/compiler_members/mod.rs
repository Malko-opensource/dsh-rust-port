pub use crate::data_values::Value;
pub type Slot = Option<Value>;
#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub struct OutsideDomain;
#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub struct Null;
#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub struct Undefined;
#[derive(Clone, Debug)] pub enum Nullable<T> { Null, Value(T) }
#[derive(Clone, Debug)] pub enum Optional<T> { Undefined, Value(T) }
use crate::data_values::{Declaration as D, Object, instantiate_literal as literal};
trait MemberValue: Sized {
    fn as_slot(&self) -> Slot;
    fn from_slot(value: Slot) -> Result<Self, OutsideDomain>;
}
macro_rules! scalar {
    ($t:ty, $v:ident) => {
        impl MemberValue for $t {
            fn as_slot(&self) -> Slot { Some(Value::$v(self.clone())) }
            fn from_slot(value: Slot) -> Result<Self, OutsideDomain> {
                match value { Some(Value::$v(v)) => Ok(v), _ => Err(OutsideDomain) }
            }
        }
    };
}
scalar!(f64, Number);
scalar!(bool, Bool);
scalar!(Vec<u16>, Text);
impl MemberValue for Value {
    fn as_slot(&self) -> Slot { Some(self.clone()) }
    fn from_slot(value: Slot) -> Result<Self, OutsideDomain> { value.ok_or(OutsideDomain) }
}
impl<T: MemberValue> MemberValue for Nullable<T> {
    fn as_slot(&self) -> Slot { match self { Self::Null => Some(Value::Null), Self::Value(v) => v.as_slot() } }
    fn from_slot(value: Slot) -> Result<Self, OutsideDomain> {
        match value { Some(Value::Null) => Ok(Self::Null), other => T::from_slot(other).map(Self::Value) }
    }
}
impl<T: MemberValue> MemberValue for Optional<T> {
    fn as_slot(&self) -> Slot { match self { Self::Undefined => None, Self::Value(v) => v.as_slot() } }
    fn from_slot(value: Slot) -> Result<Self, OutsideDomain> {
        match value { None => Ok(Self::Undefined), other => T::from_slot(other).map(Self::Value) }
    }
}
fn read_field(value: Slot, key: &[u16]) -> Result<Slot, OutsideDomain> {
    match value {
        Some(Value::Object(object)) => Ok(object.borrow().get(key).cloned()),
        _ => Err(OutsideDomain)
    }
}
fn fresh_object<const N: usize>(fields: [(&[u16], Value); N]) -> Value {
    let mut object = Object::default();
    for (key, value) in fields { object.set(key.to_vec(), value); }
    Value::Object(std::rc::Rc::new(std::cell::RefCell::new(object)))
}
pub mod members_2b9867a1ea9db949;
pub mod members_87737ab7eb5c67d2;
pub mod members_516e6974c30ba0f9;
pub mod members_9b900153a85bb382;
pub mod members_7eb836c8522c76c6;
pub mod members_89300ceb359ee27b;
pub mod members_f4b42c07bf7f7ff2;
pub mod members_2e0651680c30a235;
pub mod members_0ff718ba7b390e9d;
