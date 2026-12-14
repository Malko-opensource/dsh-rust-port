#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_ModelListingConfig {
    identity: std::rc::Rc<()>,
    f_modelsTimeoutMs: super::Reader<super::M_get, f64>,
    f_modelsMaxAgeMs: super::Reader<super::M_get, f64>,
}
#[derive(Clone)] pub struct T_ModelListingConfig(std::rc::Rc<std::cell::RefCell<D_ModelListingConfig>>);
impl T_ModelListingConfig {
    pub fn new(f_modelsTimeoutMs: super::Reader<super::M_get, f64>, f_modelsMaxAgeMs: super::Reader<super::M_get, f64>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ModelListingConfig{identity: std::rc::Rc::new(()), f_modelsTimeoutMs, f_modelsMaxAgeMs})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_modelsTimeoutMs(&self)->super::Reader<super::M_get, f64>{self.0.borrow().f_modelsTimeoutMs.clone()}
    pub fn set_f_modelsTimeoutMs(&self,value:super::Reader<super::M_get, f64>){self.0.borrow_mut().f_modelsTimeoutMs=value;}
    pub fn f_modelsMaxAgeMs(&self)->super::Reader<super::M_get, f64>{self.0.borrow().f_modelsMaxAgeMs.clone()}
    pub fn set_f_modelsMaxAgeMs(&self,value:super::Reader<super::M_get, f64>){self.0.borrow_mut().f_modelsMaxAgeMs=value;}
}

