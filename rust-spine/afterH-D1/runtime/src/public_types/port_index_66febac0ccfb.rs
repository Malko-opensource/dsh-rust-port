#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_Config {
    identity: std::rc::Rc<()>,
    f_enabled: super::Reader<super::M_get, bool>,
    f_maxBytes: f64,
}
#[derive(Clone)] pub struct T_Config(std::rc::Rc<std::cell::RefCell<D_Config>>);
impl T_Config {
    pub fn new(f_enabled: super::Reader<super::M_get, bool>, f_maxBytes: f64)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_Config{identity: std::rc::Rc::new(()), f_enabled, f_maxBytes})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_enabled(&self)->super::Reader<super::M_get, bool>{self.0.borrow().f_enabled.clone()}
    pub fn set_f_enabled(&self,value:super::Reader<super::M_get, bool>){self.0.borrow_mut().f_enabled=value;}
    pub fn f_maxBytes(&self)->f64{self.0.borrow().f_maxBytes.clone()}
    pub fn set_f_maxBytes(&self,value:f64){self.0.borrow_mut().f_maxBytes=value;}
}

