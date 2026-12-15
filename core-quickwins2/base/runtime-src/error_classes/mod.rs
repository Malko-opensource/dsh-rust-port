//! Native constructors for the supported TypeScript Error and HarnessError subclasses.
mod constructor_identity;
use crate::wire::WireText;
pub use constructor_identity::{
    ClassBinding, ClassInstance, ClassTag, ErrorModuleBindings, NativeErrorConstructor,
    ERROR_CONSTRUCTOR,
};
use indexmap::IndexMap;
use std::{any::Any, fmt, sync::Arc};

/// ErrorOptions.cause is an identity-bearing process-local value, including
/// explicit JS undefined. Absence of this option means no own cause property.
#[derive(Clone)]
pub struct NativeCause {
    value: Arc<dyn Any + Send + Sync>,
    error: Option<Arc<dyn std::error::Error + Send + Sync>>,
}
impl NativeCause {
    pub fn new<T: Any + Send + Sync>(value: T) -> Self {
        Self {
            value: Arc::new(value),
            error: None,
        }
    }
    pub fn from_error<T: std::error::Error + Send + Sync + 'static>(value: T) -> Self {
        let value = Arc::new(value);
        Self {
            value: value.clone(),
            error: Some(value),
        }
    }
    pub fn downcast_ref<T: Any>(&self) -> Option<&T> {
        self.value.downcast_ref()
    }
    pub fn is_error(&self) -> bool {
        self.error.is_some() || self.value.is::<NativeError>() || self.value.is::<std::io::Error>()
    }
    pub fn identical(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.value, &other.value)
    }
}
impl fmt::Debug for NativeCause {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("NativeCause")
    }
}

#[derive(Debug, Clone)]
pub struct NativeError {
    pub owner: &'static str,
    pub class: &'static str,
    identity: Identity,
    realm: Option<Arc<()>>,
    pub has_own_message: bool,
    pub harness: bool,
    pub message: WireText,
    pub cause: Option<NativeCause>,
    // An own class field initialized to undefined still appears in Object.keys.
    pub fields: IndexMap<&'static str, Option<WireText>>,
}

#[derive(Debug, Clone)]
enum Identity {
    Registered(&'static NativeErrorConstructor),
    // Manually ported constructors outside the generated constructor domain.
    Other {
        owner: &'static str,
        class: &'static str,
        harness: bool,
    },
}

impl NativeError {
    pub(crate) fn new<const N: usize>(
        owner: &'static str,
        class: &'static str,
        harness: bool,
        message: WireText,
        cause: Option<NativeCause>,
        fields: [(&'static str, Option<WireText>); N],
    ) -> Self {
        let identity = constructor(owner, class).map_or(
            Identity::Other {
                owner,
                class,
                harness,
            },
            Identity::Registered,
        );
        Self {
            owner,
            class,
            identity,
            realm: None,
            has_own_message: true,
            harness,
            message,
            cause,
            fields: fields.into_iter().collect(),
        }
    }

    fn registered<const N: usize>(
        constructor: &'static NativeErrorConstructor,
        harness: bool,
        message: WireText,
        cause: Option<NativeCause>,
        fields: [(&'static str, Option<WireText>); N],
    ) -> Self {
        Self {
            owner: constructor.owner(),
            class: constructor.name(),
            identity: Identity::Registered(constructor),
            realm: None,
            has_own_message: true,
            harness,
            message,
            cause,
            fields: fields.into_iter().collect(),
        }
    }

    fn inherited<const N: usize>(
        constructor: &'static NativeErrorConstructor,
        message: Option<&WireText>,
        cause: Option<NativeCause>,
        fields: [(&'static str, Option<WireText>); N],
    ) -> Self {
        let mut error = Self::registered(
            constructor,
            false,
            message.cloned().unwrap_or_else(|| WireText(Vec::new())),
            cause,
            fields,
        );
        error.has_own_message = message.is_some();
        error
    }

    pub fn constructor(&self) -> Option<ClassBinding> {
        match self.identity {
            Identity::Registered(descriptor) => Some(ClassBinding {
                descriptor,
                realm: self.realm.clone(),
            }),
            Identity::Other { .. } => None,
        }
    }

    pub fn instance_of(&self, class: &'static NativeErrorConstructor) -> bool {
        self.instance_of_binding(&class.native_binding())
    }
    pub fn instance_of_binding(&self, binding: &ClassBinding) -> bool {
        if !binding.same_realm(&self.realm) {
            return false;
        }
        let class = binding.descriptor();
        match self.identity {
            Identity::Registered(ctor) => ctor.has_prototype(class),
            Identity::Other { harness, .. } => {
                class.same_identity(&ERROR_CONSTRUCTOR)
                    || harness
                        && constructor("packages/util/error/src/index.ts", "HarnessError")
                            .is_some_and(|base| base.same_identity(class))
            }
        }
    }

    pub fn is_instance_of(&self, owner: &str, class: &str) -> bool {
        match self.identity {
            Identity::Other {
                owner: own,
                class: name,
                ..
            } if own == owner && name == class => true,
            Identity::Registered(ctor) => std::iter::successors(Some(ctor), |c| c.base())
                .any(|c| c.owner() == owner && c.name() == class),
            _ => constructor(owner, class).is_some_and(|ctor| self.instance_of(ctor)),
        }
    }
    pub fn message_string(&self) -> String {
        String::from_utf16_lossy(&self.message.0)
    }
    pub fn field(&self, key: &str) -> Option<&WireText> {
        self.fields.get(key)?.as_ref()
    }
    pub fn name(&self) -> WireText {
        self.field("name")
            .cloned()
            .unwrap_or_else(|| WireText::from("Error"))
    }
    pub fn to_js_string(&self) -> WireText {
        let name = self.name();
        if name.0.is_empty() {
            return self.message.clone();
        }
        if self.message.0.is_empty() {
            return name;
        }
        join_text([name, WireText::from(": "), self.message.clone()])
    }
}

impl fmt::Display for NativeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&String::from_utf16_lossy(&self.to_js_string().0))
    }
}
impl std::error::Error for NativeError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        let cause = self.cause.as_ref()?;
        if let Some(error) = cause.error.as_deref() {
            return Some(error);
        }
        cause
            .downcast_ref::<Self>()
            .map(|e| e as &dyn std::error::Error)
    }
}
fn join_text<const N: usize>(parts: [WireText; N]) -> WireText {
    WireText(parts.into_iter().flat_map(|s| s.0).collect())
}
include!("catalog.rs");
mod dispatch;
pub(crate) mod session_sites;
pub use dispatch::{construct, constructor, CODE_LISTS};
