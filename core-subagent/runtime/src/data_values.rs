//! The runtime owns one module cache per ECMAScript realm. Cloning an array
//! or object export preserves its identity, including references nested in
//! another exported value.
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

pub enum Declaration {
    Null,
    Bool(bool),
    Number(f64),
    Text(&'static str),
    Units(&'static [u16]),
    Ref(&'static str),
    External(&'static str, &'static str),
    Array(&'static [Declaration]),
    Object(&'static [(&'static str, Declaration)]),
}

#[derive(Clone, Debug)]
pub enum Value {
    Null,
    Bool(bool),
    Number(f64),
    Text(Vec<u16>),
    Array(Rc<RefCell<Vec<Value>>>),
    Object(Rc<RefCell<Object>>),
}

#[derive(Default, Debug)]
pub struct Object(Vec<(Vec<u16>, Value)>);

impl Object {
    pub fn get(&self, key: &[u16]) -> Option<&Value> {
        self.0.iter().find(|(k, _)| k == key).map(|(_, v)| v)
    }
    pub fn set(&mut self, key: Vec<u16>, value: Value) {
        if let Some((_, existing)) = self.0.iter_mut().find(|(k, _)| *k == key) {
            *existing = value;
        } else {
            self.0.push((key, value));
        }
    }
    pub fn delete(&mut self, key: &[u16]) -> bool {
        let Some(at) = self.0.iter().position(|(k, _)| k == key) else {
            return false;
        };
        self.0.remove(at);
        true
    }
    pub fn own_keys(&self) -> Vec<&[u16]> {
        // Array-index keys precede other strings, which retain insertion order.
        fn index(key: &[u16]) -> Option<u32> {
            if key.is_empty() || key.len() > 10 || key.len() > 1 && key[0] == 48 {
                return None;
            }
            let mut value = 0u32;
            for &unit in key {
                if !(48..=57).contains(&unit) {
                    return None;
                }
                value = value.checked_mul(10)?.checked_add(u32::from(unit - 48))?;
            }
            (value != u32::MAX).then_some(value)
        }
        let mut keys: Vec<_> = self.0.iter().map(|(k, _)| &k[..]).collect();
        keys.sort_by_key(|k| index(k).unwrap_or(u32::MAX));
        keys
    }
}

type Bindings = HashMap<&'static str, Value>;
pub type Declarations = &'static [(&'static str, bool, bool, Declaration)];

fn instantiate(decl: &Declaration, locals: &Bindings, loaded: &Modules) -> Value {
    match decl {
        Declaration::Null => Value::Null,
        Declaration::Number(n) => Value::Number(*n),
        Declaration::Bool(b) => Value::Bool(*b),
        Declaration::Text(s) => Value::Text(s.encode_utf16().collect()),
        Declaration::Units(s) => Value::Text(s.to_vec()),
        Declaration::External(path, name) => loaded.0[*path][*name].clone(),
        Declaration::Ref(name) => locals[*name].clone(),
        Declaration::Array(items) => Value::Array(Rc::new(RefCell::new(
            items
                .iter()
                .map(|d| instantiate(d, locals, loaded))
                .collect(),
        ))),
        Declaration::Object(items) => {
            let mut object = Object::default();
            for (key, decl) in *items {
                object.set(
                    key.encode_utf16().collect(),
                    instantiate(decl, locals, loaded),
                );
            }
            Value::Object(Rc::new(RefCell::new(object)))
        }
    }
}

#[derive(Default)]
pub struct Modules(HashMap<&'static str, Bindings>);

// Generator-produced literals are closed over no local or imported bindings.
pub(crate) fn instantiate_literal(declaration: &Declaration) -> Value {
    instantiate(declaration, &Bindings::new(), &Modules::default())
}

impl Modules {
    pub fn load(&mut self, path: &str) -> Option<&Bindings> {
        let (name, declarations, deps) = crate::data_modules::lookup(path)?;
        if !self.0.contains_key(name) {
            for dependency in deps {
                self.load(dependency)?;
            }
            let mut locals = Bindings::new();
            let mut exports = Bindings::new();
            for (key, public, alias, decl) in declarations {
                let value = instantiate(decl, &locals, self);
                if *public {
                    exports.insert(*key, value.clone());
                }
                if !alias {
                    locals.insert(*key, value);
                }
            }
            self.0.insert(name, exports);
        }
        self.0.get(name)
    }
}
