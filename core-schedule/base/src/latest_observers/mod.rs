//! Single-threaded eager promises and live Set iteration for generated observation controllers.
use crate::data_values::{Object, Value};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

pub type Queue = Rc<dyn Fn(Box<dyn FnOnce()>)>;
pub type Listener = Rc<dyn Fn() -> Result<(), Thrown>>;
pub type Inspection = Rc<dyn Fn() -> Result<Promise<Value>, Thrown>>;

/// The supplying runtime retains the original thrown identity and implements the
/// source's Error.message getter or String(value) conversion at observation time.
#[derive(Clone)]
pub struct Thrown(pub Rc<dyn Fn() -> Result<Vec<u16>, Thrown>>);

type Reaction<T> = Box<dyn FnOnce(Result<T, Thrown>)>;
enum Settlement<T> {
    Pending(Vec<Reaction<T>>),
    Settled(Result<T, Thrown>),
}
#[derive(Clone)]
pub struct Promise<T: Clone> {
    queue: Queue,
    state: Rc<RefCell<Settlement<T>>>,
}
#[derive(Clone)]
pub struct Resolver<T: Clone>(Promise<T>);
impl<T: Clone + 'static> Resolver<T> {
    pub fn settle(&self, result: Result<T, Thrown>) { self.0.settle(result); }
}
impl<T: Clone + 'static> Promise<T> {
    pub fn deferred(queue: Queue) -> (Self, Resolver<T>) {
        let promise = Self::pending(queue);
        (promise.clone(), Resolver(promise))
    }
    fn pending(queue: Queue) -> Self {
        Self { queue, state: Rc::new(RefCell::new(Settlement::Pending(Vec::new()))) }
    }
    fn enqueue(&self, f: Reaction<T>, result: Result<T, Thrown>) {
        (self.queue)(Box::new(move || f(result)));
    }
    pub fn then(&self, f: impl FnOnce(Result<T, Thrown>) + 'static) {
        let ready = match &mut *self.state.borrow_mut() {
            Settlement::Settled(r) => r.clone(),
            Settlement::Pending(reactions) => { reactions.push(Box::new(f)); return; }
        };
        self.enqueue(Box::new(f), ready);
    }
    fn settle(&self, result: Result<T, Thrown>) {
        let reactions = {
            let mut state = self.state.borrow_mut();
            if matches!(*state, Settlement::Settled(_)) { return; }
            match std::mem::replace(&mut *state, Settlement::Settled(result.clone())) {
                Settlement::Pending(reactions) => reactions,
                Settlement::Settled(_) => unreachable!(),
            }
        };
        for f in reactions { self.enqueue(f, result.clone()); }
    }
}

#[derive(Default)]
struct Listeners {
    items: RefCell<Vec<Option<Listener>>>,
    iterators: Cell<usize>,
}
impl Listeners {
    fn compact(&self) {
        if self.iterators.get() == 0 { self.items.borrow_mut().retain(Option::is_some); }
    }
    fn subscribe(self: &Rc<Self>, f: Listener) -> Rc<dyn Fn()> {
        let mut items = self.items.borrow_mut();
        if !items.iter().flatten().any(|item| Rc::ptr_eq(item, &f)) {
            items.push(Some(f.clone()));
        }
        let listeners = self.clone();
        Rc::new(move || {
            for item in listeners.items.borrow_mut().iter_mut() {
                if item.as_ref().is_some_and(|item| Rc::ptr_eq(item, &f)) { *item = None; break; }
            }
            listeners.compact();
        })
    }
    fn clear(&self) {
        for item in self.items.borrow_mut().iter_mut() { *item = None; }
        self.compact();
    }
    fn notify(&self) -> Result<(), Thrown> {
        self.iterators.set(self.iterators.get() + 1);
        // Keep existing cursors valid across clear, delete, re-add and nested notification.
        let mut i = 0;
        let result = loop {
            let item = self.items.borrow().get(i).cloned();
            let Some(item) = item else { break Ok(()); };
            i += 1;
            if let Some(f) = item {
                if let Err(e) = f() { break Err(e); }
            }
        };
        self.iterators.set(self.iterators.get() - 1);
        self.compact();
        result
    }
}

pub fn object(items: impl IntoIterator<Item = (Vec<u16>, Value)>) -> Value {
    let mut object = Object::default();
    for (key, value) in items { object.set(key, value); }
    Value::Object(Rc::new(RefCell::new(object)))
}
pub type FailureObject = fn(Vec<u16>) -> Value;

#[derive(Clone, Copy)]
pub enum Recovery { TryAwait, PromiseCatch }
struct Instance {
    queue: Queue,
    inspect: Inspection,
    failure: FailureObject,
    value: RefCell<Value>,
    listeners: Rc<Listeners>,
    generation: Cell<f64>,
    closed: Cell<bool>,
}
#[derive(Clone)]
pub struct Latest(Rc<Instance>);
impl Latest {
    pub fn new(queue: Queue, inspect: Inspection, initial: Value, failure: FailureObject) -> Self {
        Self(Rc::new(Instance { queue, inspect, failure, value: RefCell::new(initial),
            listeners: Rc::default(), generation: Cell::new(0.0), closed: Cell::new(false) }))
    }
    pub fn snapshot(&self) -> Value { self.0.value.borrow().clone() }
    pub fn subscribe(&self, f: Listener) -> Rc<dyn Fn()> { self.0.listeners.subscribe(f) }
    pub fn stop(&self) { self.0.closed.set(true); self.0.listeners.clear(); }
    pub fn resolved(&self) -> Promise<()> {
        let done = Promise::pending(self.0.queue.clone());
        done.settle(Ok(()));
        done
    }
    fn recover(&self, result: Result<Value, Thrown>) -> Result<Value, Thrown> {
        result.or_else(|e| (e.0)().map(self.0.failure))
    }
    fn publish(&self, generation: f64, result: Result<Value, Thrown>) -> Result<(), Thrown> {
        let value = result?;
        if self.0.generation.get() != generation || self.0.closed.get() { return Ok(()); }
        self.0.value.replace(value);
        self.0.listeners.notify()
    }
    pub fn refresh(&self, recovery: Recovery) -> Promise<()> {
        let generation = self.0.generation.get() + 1.0;
        self.0.generation.set(generation);
        let done = Promise::pending(self.0.queue.clone());
        match ((self.0.inspect)(), recovery) {
            (Err(e), Recovery::TryAwait) => done.settle(self.publish(generation, self.recover(Err(e)))),
            (Err(e), Recovery::PromiseCatch) => done.settle(Err(e)),
            (Ok(pending), Recovery::TryAwait) => {
                let owner = self.clone();
                let complete = done.clone();
                pending.then(move |r| complete.settle(owner.publish(generation, owner.recover(r))));
            }
            (Ok(pending), Recovery::PromiseCatch) => {
                let caught = Promise::pending(self.0.queue.clone());
                let recovered = caught.clone();
                let owner = self.clone();
                pending.then(move |r| recovered.settle(owner.recover(r)));
                let owner = self.clone();
                let complete = done.clone();
                caught.then(move |r| complete.settle(owner.publish(generation, r)));
            }
        }
        done
    }
}

pub mod port_availability_e8a3ea536611;
pub mod port_availability_23dc1d5435f5;
