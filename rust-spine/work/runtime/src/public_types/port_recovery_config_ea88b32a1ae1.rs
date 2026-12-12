#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_ConnectionRecoveryConfig {
    identity: std::rc::Rc<()>,
    f_backoffBaseMs: super::MaybeMissing<f64>,
    f_backoffFactor: super::MaybeMissing<f64>,
    f_backoffMaxMs: super::MaybeMissing<f64>,
    f_generationReadyWarnMs: super::MaybeMissing<f64>,
    f_generationReadyTimeoutMs: super::MaybeMissing<f64>,
}
#[derive(Clone)] pub struct T_ConnectionRecoveryConfig(std::rc::Rc<std::cell::RefCell<D_ConnectionRecoveryConfig>>);
impl T_ConnectionRecoveryConfig {
    pub fn new(f_backoffBaseMs: super::MaybeMissing<f64>, f_backoffFactor: super::MaybeMissing<f64>, f_backoffMaxMs: super::MaybeMissing<f64>, f_generationReadyWarnMs: super::MaybeMissing<f64>, f_generationReadyTimeoutMs: super::MaybeMissing<f64>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ConnectionRecoveryConfig{identity: std::rc::Rc::new(()), f_backoffBaseMs, f_backoffFactor, f_backoffMaxMs, f_generationReadyWarnMs, f_generationReadyTimeoutMs})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_backoffBaseMs(&self)->super::MaybeMissing<f64>{self.0.borrow().f_backoffBaseMs.clone()}
    pub fn set_f_backoffBaseMs(&self,value:super::MaybeMissing<f64>){self.0.borrow_mut().f_backoffBaseMs=value;}
    pub fn f_backoffFactor(&self)->super::MaybeMissing<f64>{self.0.borrow().f_backoffFactor.clone()}
    pub fn set_f_backoffFactor(&self,value:super::MaybeMissing<f64>){self.0.borrow_mut().f_backoffFactor=value;}
    pub fn f_backoffMaxMs(&self)->super::MaybeMissing<f64>{self.0.borrow().f_backoffMaxMs.clone()}
    pub fn set_f_backoffMaxMs(&self,value:super::MaybeMissing<f64>){self.0.borrow_mut().f_backoffMaxMs=value;}
    pub fn f_generationReadyWarnMs(&self)->super::MaybeMissing<f64>{self.0.borrow().f_generationReadyWarnMs.clone()}
    pub fn set_f_generationReadyWarnMs(&self,value:super::MaybeMissing<f64>){self.0.borrow_mut().f_generationReadyWarnMs=value;}
    pub fn f_generationReadyTimeoutMs(&self)->super::MaybeMissing<f64>{self.0.borrow().f_generationReadyTimeoutMs.clone()}
    pub fn set_f_generationReadyTimeoutMs(&self,value:super::MaybeMissing<f64>){self.0.borrow_mut().f_generationReadyTimeoutMs=value;}
}
pub struct F_ConnectionRecoveryConfig {
    f_backoffBaseMs: super::MaybeMissing<f64>,
    f_backoffFactor: super::MaybeMissing<f64>,
    f_backoffMaxMs: super::MaybeMissing<f64>,
    f_generationReadyWarnMs: super::MaybeMissing<f64>,
    f_generationReadyTimeoutMs: super::MaybeMissing<f64>,
}
impl F_ConnectionRecoveryConfig {
    pub fn new(f_backoffBaseMs: super::MaybeMissing<f64>, f_backoffFactor: super::MaybeMissing<f64>, f_backoffMaxMs: super::MaybeMissing<f64>, f_generationReadyWarnMs: super::MaybeMissing<f64>, f_generationReadyTimeoutMs: super::MaybeMissing<f64>)->Self{Self{f_backoffBaseMs, f_backoffFactor, f_backoffMaxMs, f_generationReadyWarnMs, f_generationReadyTimeoutMs}}
    pub fn f_backoffBaseMs(&self)->&super::MaybeMissing<f64>{&self.f_backoffBaseMs}
    pub fn f_backoffFactor(&self)->&super::MaybeMissing<f64>{&self.f_backoffFactor}
    pub fn f_backoffMaxMs(&self)->&super::MaybeMissing<f64>{&self.f_backoffMaxMs}
    pub fn f_generationReadyWarnMs(&self)->&super::MaybeMissing<f64>{&self.f_generationReadyWarnMs}
    pub fn f_generationReadyTimeoutMs(&self)->&super::MaybeMissing<f64>{&self.f_generationReadyTimeoutMs}
}

