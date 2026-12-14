#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_ReconnectConfig {
    identity: std::rc::Rc<()>,
    f_enabled: super::MaybeMissing<bool>,
    f_initialDelayMs: super::MaybeMissing<f64>,
    f_maxDelayMs: super::MaybeMissing<f64>,
    f_maxAttempts: super::MaybeMissing<f64>,
}
#[derive(Clone)] pub struct T_ReconnectConfig(std::rc::Rc<std::cell::RefCell<D_ReconnectConfig>>);
impl T_ReconnectConfig {
    pub fn new(f_enabled: super::MaybeMissing<bool>, f_initialDelayMs: super::MaybeMissing<f64>, f_maxDelayMs: super::MaybeMissing<f64>, f_maxAttempts: super::MaybeMissing<f64>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ReconnectConfig{identity: std::rc::Rc::new(()), f_enabled, f_initialDelayMs, f_maxDelayMs, f_maxAttempts})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_enabled(&self)->super::MaybeMissing<bool>{self.0.borrow().f_enabled.clone()}
    pub fn set_f_enabled(&self,value:super::MaybeMissing<bool>){self.0.borrow_mut().f_enabled=value;}
    pub fn f_initialDelayMs(&self)->super::MaybeMissing<f64>{self.0.borrow().f_initialDelayMs.clone()}
    pub fn set_f_initialDelayMs(&self,value:super::MaybeMissing<f64>){self.0.borrow_mut().f_initialDelayMs=value;}
    pub fn f_maxDelayMs(&self)->super::MaybeMissing<f64>{self.0.borrow().f_maxDelayMs.clone()}
    pub fn set_f_maxDelayMs(&self,value:super::MaybeMissing<f64>){self.0.borrow_mut().f_maxDelayMs=value;}
    pub fn f_maxAttempts(&self)->super::MaybeMissing<f64>{self.0.borrow().f_maxAttempts.clone()}
    pub fn set_f_maxAttempts(&self,value:super::MaybeMissing<f64>){self.0.borrow_mut().f_maxAttempts=value;}
}
pub struct F_ReconnectConfig {
    f_enabled: super::MaybeMissing<bool>,
    f_initialDelayMs: super::MaybeMissing<f64>,
    f_maxDelayMs: super::MaybeMissing<f64>,
    f_maxAttempts: super::MaybeMissing<f64>,
}
impl F_ReconnectConfig {
    pub fn new(f_enabled: super::MaybeMissing<bool>, f_initialDelayMs: super::MaybeMissing<f64>, f_maxDelayMs: super::MaybeMissing<f64>, f_maxAttempts: super::MaybeMissing<f64>)->Self{Self{f_enabled, f_initialDelayMs, f_maxDelayMs, f_maxAttempts}}
    pub fn f_enabled(&self)->&super::MaybeMissing<bool>{&self.f_enabled}
    pub fn f_initialDelayMs(&self)->&super::MaybeMissing<f64>{&self.f_initialDelayMs}
    pub fn f_maxDelayMs(&self)->&super::MaybeMissing<f64>{&self.f_maxDelayMs}
    pub fn f_maxAttempts(&self)->&super::MaybeMissing<f64>{&self.f_maxAttempts}
}

struct D_ConnectionOutcome {
    identity: std::rc::Rc<()>,
    f_error: super::MaybeMissing<super::Unknown>,
}
#[derive(Clone)] pub struct T_ConnectionOutcome(std::rc::Rc<std::cell::RefCell<D_ConnectionOutcome>>);
impl T_ConnectionOutcome {
    pub fn new(f_error: super::MaybeMissing<super::Unknown>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ConnectionOutcome{identity: std::rc::Rc::new(()), f_error})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_error(&self)->super::MaybeMissing<super::Unknown>{self.0.borrow().f_error.clone()}
    pub fn set_f_error(&self,value:super::MaybeMissing<super::Unknown>){self.0.borrow_mut().f_error=value;}
}

