//! Native identity of an original class binding, shared by every import alias.
use super::{NativeCause, NativeError, WireText};
use crate::data_values::Value;
use std::{collections::HashMap, marker::PhantomData, sync::Arc};

type Construct = fn(&[WireText], Option<NativeCause>) -> Option<NativeError>;

#[derive(Debug)]
pub struct NativeErrorConstructor {
    owner: &'static str,
    name: &'static str,
    base: Option<&'static Self>,
    construct: Construct,
}

impl NativeErrorConstructor {
    pub(super) const fn declared(
        owner: &'static str,
        name: &'static str,
        base: &'static Self,
        construct: Construct,
    ) -> Self {
        Self {
            owner,
            name,
            base: Some(base),
            construct,
        }
    }

    pub fn owner(&self) -> &'static str {
        self.owner
    }
    pub fn name(&self) -> &'static str {
        self.name
    }
    pub fn base(&self) -> Option<&'static Self> {
        self.base
    }
    pub fn same_identity(&self, other: &Self) -> bool {
        std::ptr::eq(self, other)
    }
    pub(super) fn has_prototype(&'static self, other: &'static Self) -> bool {
        std::iter::successors(Some(self), |c| c.base()).any(|c| c.same_identity(other))
    }
    /// Bind this source declaration in a separate runtime realm.
    pub fn in_realm(&'static self, realm: &ErrorModuleBindings) -> ClassBinding {
        ClassBinding {
            descriptor: self,
            realm: Some(realm.identity.clone()),
        }
    }
    pub fn native_binding(&'static self) -> ClassBinding {
        ClassBinding {
            descriptor: self,
            realm: None,
        }
    }
    pub fn construct(&self, args: &[WireText], cause: Option<NativeCause>) -> Option<NativeError> {
        (self.construct)(args, cause)
    }
}

/// A public constructor value to pass across module or realm boundaries.
#[derive(Debug, Clone)]
pub struct ClassBinding {
    pub(super) descriptor: &'static NativeErrorConstructor,
    pub(super) realm: Option<Arc<()>>,
}

impl ClassBinding {
    pub fn descriptor(&self) -> &'static NativeErrorConstructor {
        self.descriptor
    }
    pub fn base(&self) -> Option<Self> {
        Some(Self {
            descriptor: self.descriptor.base()?,
            realm: self.realm.clone(),
        })
    }
    pub fn same_identity(&self, other: &Self) -> bool {
        self.descriptor.same_identity(other.descriptor) && self.same_realm(&other.realm)
    }
    pub(super) fn same_realm(&self, other: &Option<Arc<()>>) -> bool {
        match (&self.realm, other) {
            (None, None) => true,
            (Some(a), Some(b)) => Arc::ptr_eq(a, b),
            _ => false,
        }
    }
    pub fn construct(&self, args: &[WireText], cause: Option<NativeCause>) -> Option<NativeError> {
        let mut value = self.descriptor.construct(args, cause)?;
        value.realm = self.realm.clone();
        Some(value)
    }
}

pub static ERROR_CONSTRUCTOR: NativeErrorConstructor = NativeErrorConstructor {
    owner: "",
    name: "Error",
    base: None,
    construct: |args, cause| {
        (args.len() <= 1)
            .then(|| NativeError::inherited(&ERROR_CONSTRUCTOR, args.first(), cause, []))
    },
};

pub trait ClassTag {
    fn constructor() -> &'static NativeErrorConstructor;
}

/// Checked borrow of the existing error, including instances of a derived class.
pub struct ClassInstance<'a, Class: ClassTag> {
    error: &'a NativeError,
    class: PhantomData<Class>,
}

impl<'a, Class: ClassTag> ClassInstance<'a, Class> {
    pub fn try_ref(error: &'a NativeError) -> Option<Self> {
        error.instance_of(Class::constructor()).then_some(Self {
            error,
            class: PhantomData,
        })
    }
    pub fn try_ref_in(error: &'a NativeError, realm: &ErrorModuleBindings) -> Option<Self> {
        error
            .instance_of_binding(&Class::constructor().in_realm(realm))
            .then_some(Self {
                error,
                class: PhantomData,
            })
    }
    pub fn as_error(&self) -> &'a NativeError {
        self.error
    }
}

/// A realm owns its mutable literal exports. Re-exports retain Rc identity.
#[derive(Default)]
pub struct ErrorModuleBindings {
    identity: Arc<()>,
    literals: HashMap<(&'static str, &'static str), Value>,
}

impl ErrorModuleBindings {
    pub(crate) fn literal(
        &mut self,
        owner: &'static str,
        name: &'static str,
        create: fn() -> Value,
    ) -> Value {
        self.literals
            .entry((owner, name))
            .or_insert_with(create)
            .clone()
    }
}

pub(super) fn string_array(strings: &[&str]) -> Value {
    Value::Array(std::rc::Rc::new(std::cell::RefCell::new(
        strings
            .iter()
            .map(|s| Value::Text(s.encode_utf16().collect()))
            .collect(),
    )))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aliases_share_one_mutable_literal_instance_only_in_their_own_realm() {
        const OWNER: &str = "fixture/src/error.ts";
        fn make() -> Value {
            string_array(&["code"])
        }
        let mut first = ErrorModuleBindings::default();
        let Value::Array(original) = first.literal(OWNER, "CODES", make) else {
            unreachable!()
        };
        original.borrow_mut().clear();
        let Value::Array(alias) = first.literal(OWNER, "CODES", || panic!("initialized twice"))
        else {
            unreachable!()
        };
        assert!(std::rc::Rc::ptr_eq(&original, &alias));
        assert!(alias.borrow().is_empty());
        let Value::Array(other) = ErrorModuleBindings::default().literal(OWNER, "CODES", make)
        else {
            unreachable!()
        };
        assert!(!std::rc::Rc::ptr_eq(&original, &other));
        assert_eq!(other.borrow().len(), 1);
    }
}
