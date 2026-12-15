#![allow(non_snake_case,non_camel_case_types,dead_code)]

pub use crate::public_types::port_child_agent_c2b2a2393172::T_DelegatedPolicyOverrides as T_DelegatedPolicyOverrides;

struct D_Config {
    identity: std::rc::Rc<()>,
    f_maxActiveSubagents: super::Reader<super::M_get, f64>,
    f_maxDepth: super::Reader<super::M_get, f64>,
}
#[derive(Clone)] pub struct T_Config(std::rc::Rc<std::cell::RefCell<D_Config>>);
impl T_Config {
    pub fn new(f_maxActiveSubagents: super::Reader<super::M_get, f64>, f_maxDepth: super::Reader<super::M_get, f64>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_Config{identity: std::rc::Rc::new(()), f_maxActiveSubagents, f_maxDepth})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_maxActiveSubagents(&self)->super::Reader<super::M_get, f64>{self.0.borrow().f_maxActiveSubagents.clone()}
    pub fn set_f_maxActiveSubagents(&self,value:super::Reader<super::M_get, f64>){self.0.borrow_mut().f_maxActiveSubagents=value;}
    pub fn f_maxDepth(&self)->super::Reader<super::M_get, f64>{self.0.borrow().f_maxDepth.clone()}
    pub fn set_f_maxDepth(&self,value:super::Reader<super::M_get, f64>){self.0.borrow_mut().f_maxDepth=value;}
}

