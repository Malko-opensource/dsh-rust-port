//! Realm-local exports for closed TypeScript modules that construct callable values.
use crate::error_classes::{ErrorModuleBindings, NativeError, ERROR_CONSTRUCTOR};
use crate::wire::WireText;
use indexmap::IndexMap;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

#[derive(Clone, Debug)]
pub enum Value {
    Undefined,
    Null,
    Bool(bool),
    Number(f64),
    Text(WireText),
    Object(Rc<RefCell<Fields>>),
    Function(Rc<Function>),
    FunctionPrototype(Rc<Function>),
    Error(Rc<RefCell<NativeError>>),
}

pub type Fields = IndexMap<Vec<u16>, Value>;

#[derive(Clone, Debug)]
pub enum CallError {
    Thrown(Value),
    OutsideTypedDomain,
}

#[derive(Debug)]
pub struct Function {
    pub name: &'static str,
    pub length: usize,
    pub constructable: bool,
    pub fields: RefCell<Fields>,
    pub prototype_fields: RefCell<Fields>,
    host: Rc<Host>,
    action: Action,
}

#[derive(Debug)]
enum Action {
    Error(&'static Recipe),
    Factory(&'static Recipe),
    Refuse(&'static Recipe, WireText, WireText),
}

type ConsoleError = dyn Fn(&WireText) -> Result<(), CallError>;
struct Host {
    constructors: ErrorModuleBindings,
    console_error: Box<ConsoleError>,
}
impl std::fmt::Debug for Host {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("FactoryHost")
    }
}

#[derive(Debug)]
pub struct Recipe {
    pub message: &'static [&'static [u16]],
    pub substitutions: &'static [usize],
    pub field: &'static str,
    pub value: &'static [u16],
    pub closure_name: &'static str,
}

impl Recipe {
    fn error(&self, host: &Host, a: &WireText, b: &WireText) -> Result<Value, CallError> {
        let mut message = self.message[0].to_vec();
        for (i, &param) in self.substitutions.iter().enumerate() {
            message.extend_from_slice(if param == 0 { &a.0 } else { &b.0 });
            message.extend_from_slice(self.message[i + 1]);
        }
        let text = WireText(message);
        (host.console_error)(&text)?;
        let mut error = ERROR_CONSTRUCTOR
            .in_realm(&host.constructors)
            .construct(&[text], None)
            .expect("the intrinsic Error accepts a single UTF-16 message");
        error
            .fields
            .insert(self.field, Some(WireText(self.value.to_vec())));
        Ok(Value::Error(Rc::new(RefCell::new(error))))
    }
}

impl Function {
    fn value(host: &Rc<Host>, name: &'static str, length: usize, action: Action) -> Value {
        Value::Function(Rc::new(Self {
            name,
            length,
            constructable: true,
            fields: RefCell::default(),
            prototype_fields: RefCell::default(),
            host: Rc::clone(host),
            action,
        }))
    }

    pub fn call(&self, args: &[Value]) -> Result<Value, CallError> {
        match &self.action {
            Action::Refuse(spec, a, b) => Err(CallError::Thrown(spec.error(&self.host, a, b)?)),
            Action::Error(spec) | Action::Factory(spec) => {
                let [Value::Text(a), Value::Text(b), ..] = args else {
                    return Err(CallError::OutsideTypedDomain);
                };
                if matches!(self.action, Action::Error(_)) {
                    spec.error(&self.host, a, b)
                } else {
                    Ok(Self::value(
                        &self.host,
                        spec.closure_name,
                        0,
                        Action::Refuse(spec, a.clone(), b.clone()),
                    ))
                }
            }
        }
    }

    pub fn construct(&self, args: &[Value]) -> Result<Value, CallError> {
        // All approved normal functions return objects or throw. Their incoming
        // this and the fresh receiver are unobserved by the original body.
        self.call(args)
    }
}

impl Value {
    pub fn get(&self, key: &[u16]) -> Option<Value> {
        match self {
            Self::Object(fields) => fields.borrow().get(key).cloned(),
            Self::Function(f) => {
                if key.iter().copied().eq("name".encode_utf16()) {
                    return Some(Self::Text(WireText::from(f.name)));
                }
                if key.iter().copied().eq("length".encode_utf16()) {
                    return Some(Self::Number(f.length as f64));
                }
                if let Some(value) = f.fields.borrow().get(key) {
                    return Some(value.clone());
                }
                if key.iter().copied().eq("prototype".encode_utf16()) {
                    return Some(Self::FunctionPrototype(Rc::clone(f)));
                }
                None
            }
            Self::FunctionPrototype(f) => {
                if let Some(value) = f.prototype_fields.borrow().get(key) {
                    return Some(value.clone());
                }
                key.iter()
                    .copied()
                    .eq("constructor".encode_utf16())
                    .then(|| Self::Function(Rc::clone(f)))
            }
            Self::Error(e) => {
                let e = e.borrow();
                if key.iter().copied().eq("message".encode_utf16()) {
                    return Some(Self::Text(e.message.clone()));
                }
                if key.iter().copied().eq("name".encode_utf16()) {
                    return Some(Self::Text(e.name()));
                }
                e.fields
                    .iter()
                    .find(|(k, _)| k.encode_utf16().eq(key.iter().copied()))
                    .map(|(_, v)| v.clone().map(Self::Text).unwrap_or(Self::Undefined))
            }
            _ => None,
        }
    }

    /// ECMAScript array-index keys precede the remaining insertion-ordered keys.
    pub fn own_enumerable_keys(&self) -> Vec<Vec<u16>> {
        fn array_index(key: &[u16]) -> u32 {
            if key.is_empty() || key.len() > 10 || key.len() > 1 && key[0] == 48 {
                return u32::MAX;
            }
            let mut n = 0u32;
            for unit in key {
                if !(48..=57).contains(unit) {
                    return u32::MAX;
                }
                let Some(next) = n
                    .checked_mul(10)
                    .and_then(|v| v.checked_add(u32::from(*unit - 48)))
                else {
                    return u32::MAX;
                };
                n = next;
            }
            n
        }
        let mut keys: Vec<Vec<u16>> = match self {
            Self::Object(o) => o.borrow().keys().cloned().collect(),
            Self::Function(f) => f.fields.borrow().keys().cloned().collect(),
            Self::FunctionPrototype(f) => f.prototype_fields.borrow().keys().cloned().collect(),
            Self::Error(e) => e
                .borrow()
                .fields
                .keys()
                .map(|s| s.encode_utf16().collect())
                .collect(),
            _ => vec![],
        };
        keys.sort_by_key(|k| array_index(k));
        keys
    }

    pub fn same_reference(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Function(a), Self::Function(b))
            | (Self::FunctionPrototype(a), Self::FunctionPrototype(b)) => Rc::ptr_eq(a, b),
            (Self::Object(a), Self::Object(b)) => Rc::ptr_eq(a, b),
            (Self::Error(a), Self::Error(b)) => Rc::ptr_eq(a, b),
            _ => false,
        }
    }
}

pub enum Expr {
    Undefined,
    Null,
    Bool(bool),
    Number(f64),
    Text(&'static [u16]),
    Local(&'static str),
    External(&'static str, &'static str),
    Object(&'static [(&'static str, Expr)]),
    Assign(&'static Expr, &'static [(&'static str, Expr)]),
    ErrorProducer(&'static str, &'static Recipe),
    Factory(&'static str, &'static Recipe),
    Invoke(&'static Expr, &'static Expr, &'static Expr),
    DirectRefusal(&'static str, &'static Expr, &'static Expr, &'static Expr),
}
pub struct Definition {
    pub path: &'static str,
    pub imports: &'static [&'static str],
    pub bindings: &'static [(&'static str, Expr)],
    pub exports: &'static [(&'static str, &'static str)],
}
pub type Namespace = IndexMap<&'static str, Value>;

pub struct Realm {
    host: Rc<Host>,
    modules: HashMap<&'static str, Rc<Namespace>>,
}
impl Realm {
    /// The callback receives the original UTF-16 console message in this realm.
    pub fn new(console_error: impl Fn(&WireText) -> Result<(), CallError> + 'static) -> Self {
        let host = Host {
            constructors: ErrorModuleBindings::default(),
            console_error: Box::new(console_error),
        };
        Self {
            host: Rc::new(host),
            modules: HashMap::new(),
        }
    }
    pub fn constructors(&self) -> &ErrorModuleBindings {
        &self.host.constructors
    }

    /// The proved entries of an owning table, after that table's host initialization.
    pub fn load_registered(&mut self, registry: &str, specifier: &str) -> Option<Rc<Namespace>> {
        self.load(crate::factory_modules::registered_path(
            registry, specifier,
        )?)
    }

    pub fn load(&mut self, path: &str) -> Option<Rc<Namespace>> {
        if let Some(ns) = self.modules.get(path) {
            return Some(ns.clone());
        }
        let definition = crate::factory_modules::definition(path)?;
        for p in definition.imports {
            self.load(p)?;
        }
        let mut locals = Namespace::new();
        for (name, expression) in definition.bindings {
            let value = self.eval(expression, &locals);
            locals.insert(*name, value);
        }
        // ESM namespace own keys are in UTF-16 lexical order, not definition order.
        let mut names = definition.exports.to_vec();
        names.sort_by(|a, b| a.0.encode_utf16().cmp(b.0.encode_utf16()));
        let ns = Rc::new(
            names
                .into_iter()
                .map(|(key, name)| (key, locals[name].clone()))
                .collect::<Namespace>(),
        );
        self.modules.insert(definition.path, ns.clone());
        Some(ns)
    }

    fn eval(&self, expr: &Expr, locals: &Namespace) -> Value {
        let fields = |pairs: &'static [(&'static str, Expr)]| {
            pairs
                .iter()
                .map(|(k, v)| (k.encode_utf16().collect(), self.eval(v, locals)))
                .collect::<Fields>()
        };
        match expr {
            Expr::Undefined => Value::Undefined,
            Expr::Null => Value::Null,
            Expr::Number(n) => Value::Number(*n),
            Expr::Bool(b) => Value::Bool(*b),
            Expr::Text(s) => Value::Text(WireText(s.to_vec())),
            Expr::Local(key) => locals[*key].clone(),
            Expr::External(path, key) => self.modules[*path][*key].clone(),
            Expr::Object(entries) => Value::Object(Rc::new(RefCell::new(fields(entries)))),
            Expr::Assign(base, entries) => {
                let value = self.eval(base, locals);
                let Value::Function(f) = &value else {
                    unreachable!("proved callable assignment target")
                };
                f.fields.borrow_mut().extend(fields(entries));
                value
            }
            Expr::ErrorProducer(name, recipe) => {
                Function::value(&self.host, name, 2, Action::Error(recipe))
            }
            Expr::Factory(name, recipe) => {
                Function::value(&self.host, name, 2, Action::Factory(recipe))
            }
            Expr::Invoke(func, a, b) | Expr::DirectRefusal(_, func, a, b) => {
                let (Value::Function(f), Value::Text(a), Value::Text(b)) = (
                    self.eval(func, locals),
                    self.eval(a, locals),
                    self.eval(b, locals),
                ) else {
                    unreachable!("proved factory inputs")
                };
                let (name, recipe) = match (expr, &f.action) {
                    (Expr::Invoke(_, _, _), Action::Factory(spec)) => (spec.closure_name, *spec),
                    (Expr::DirectRefusal(name, _, _, _), Action::Error(spec)) => (*name, *spec),
                    _ => unreachable!("proved factory symbol"),
                };
                Function::value(&self.host, name, 0, Action::Refuse(recipe, a, b))
            }
        }
    }
}
