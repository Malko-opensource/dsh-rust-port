#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_ContextMenuConfig {
    identity: std::rc::Rc<()>,
    f_resolutionTimeoutMs: super::Reader<super::M_get, f64>,
}
#[derive(Clone)] pub struct T_ContextMenuConfig(std::rc::Rc<std::cell::RefCell<D_ContextMenuConfig>>);
impl T_ContextMenuConfig {
    pub fn new(f_resolutionTimeoutMs: super::Reader<super::M_get, f64>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ContextMenuConfig{identity: std::rc::Rc::new(()), f_resolutionTimeoutMs})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_resolutionTimeoutMs(&self)->super::Reader<super::M_get, f64>{self.0.borrow().f_resolutionTimeoutMs.clone()}
    pub fn set_f_resolutionTimeoutMs(&self,value:super::Reader<super::M_get, f64>){self.0.borrow_mut().f_resolutionTimeoutMs=value;}
}

