#![allow(non_snake_case, non_camel_case_types)]
use super::{object, Inspection, Latest, Listener, Promise, Queue, Recovery};
use crate::data_values::Value;
use std::rc::Rc;
pub type T_ReadinessInspection = Inspection;
#[derive(Clone)]
pub struct T_CloudReadiness(Latest);
impl T_CloudReadiness {
    pub fn new(queue: Queue, inspect: Inspection) -> Self {
        Self(Latest::new(queue,inspect,object([(vec![112,104,97,115,101],Value::Text(vec![117,110,97,118,97,105,108,97,98,108,101])),(vec![114,101,97,115,111,110],Value::Text(vec![115,105,103,110,45,105,110,45,114,101,113,117,105,114,101,100]))]),|message| object([(vec![112,104,97,115,101],Value::Text(vec![102,97,105,108,101,100])),(vec![109,101,115,115,97,103,101],Value::Text(message))])))
    }
    pub fn m_snapshot(&self) -> Value { self.0.snapshot() }
    pub fn m_subscribe(&self, listener: Listener) -> Rc<dyn Fn()> { self.0.subscribe(listener) }
    pub fn m_refresh(&self) -> Promise<()> { self.0.refresh(Recovery::TryAwait) }
    pub fn m_dispose(&self) { self.0.stop() }
    pub fn m_prepare(&self) { self.m_refresh(); }
    pub fn m_cancel(&self) -> Promise<()> { self.0.resolved() }
}
