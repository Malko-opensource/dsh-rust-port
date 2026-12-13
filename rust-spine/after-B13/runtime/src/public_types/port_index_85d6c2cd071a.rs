#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_Config {
    identity: std::rc::Rc<()>,
    f_cwd: super::Reader<super::M_get, super::MaybeUndefined<crate::wire::WireText>>,
    f_timeoutMs: super::Reader<super::M_get, f64>,
    f_maxTimeoutMs: super::Reader<super::M_get, f64>,
    f_maxOutputBytes: super::Reader<super::M_get, f64>,
    f_maxSpillBytes: super::Reader<super::M_get, f64>,
    f_graceMs: super::Reader<super::M_get, f64>,
    f_pwshPath: super::Reader<super::M_get, super::MaybeUndefined<crate::wire::WireText>>,
}
#[derive(Clone)] pub struct T_Config(std::rc::Rc<std::cell::RefCell<D_Config>>);
impl T_Config {
    pub fn new(f_cwd: super::Reader<super::M_get, super::MaybeUndefined<crate::wire::WireText>>, f_timeoutMs: super::Reader<super::M_get, f64>, f_maxTimeoutMs: super::Reader<super::M_get, f64>, f_maxOutputBytes: super::Reader<super::M_get, f64>, f_maxSpillBytes: super::Reader<super::M_get, f64>, f_graceMs: super::Reader<super::M_get, f64>, f_pwshPath: super::Reader<super::M_get, super::MaybeUndefined<crate::wire::WireText>>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_Config{identity: std::rc::Rc::new(()), f_cwd, f_timeoutMs, f_maxTimeoutMs, f_maxOutputBytes, f_maxSpillBytes, f_graceMs, f_pwshPath})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_cwd(&self)->super::Reader<super::M_get, super::MaybeUndefined<crate::wire::WireText>>{self.0.borrow().f_cwd.clone()}
    pub fn set_f_cwd(&self,value:super::Reader<super::M_get, super::MaybeUndefined<crate::wire::WireText>>){self.0.borrow_mut().f_cwd=value;}
    pub fn f_timeoutMs(&self)->super::Reader<super::M_get, f64>{self.0.borrow().f_timeoutMs.clone()}
    pub fn set_f_timeoutMs(&self,value:super::Reader<super::M_get, f64>){self.0.borrow_mut().f_timeoutMs=value;}
    pub fn f_maxTimeoutMs(&self)->super::Reader<super::M_get, f64>{self.0.borrow().f_maxTimeoutMs.clone()}
    pub fn set_f_maxTimeoutMs(&self,value:super::Reader<super::M_get, f64>){self.0.borrow_mut().f_maxTimeoutMs=value;}
    pub fn f_maxOutputBytes(&self)->super::Reader<super::M_get, f64>{self.0.borrow().f_maxOutputBytes.clone()}
    pub fn set_f_maxOutputBytes(&self,value:super::Reader<super::M_get, f64>){self.0.borrow_mut().f_maxOutputBytes=value;}
    pub fn f_maxSpillBytes(&self)->super::Reader<super::M_get, f64>{self.0.borrow().f_maxSpillBytes.clone()}
    pub fn set_f_maxSpillBytes(&self,value:super::Reader<super::M_get, f64>){self.0.borrow_mut().f_maxSpillBytes=value;}
    pub fn f_graceMs(&self)->super::Reader<super::M_get, f64>{self.0.borrow().f_graceMs.clone()}
    pub fn set_f_graceMs(&self,value:super::Reader<super::M_get, f64>){self.0.borrow_mut().f_graceMs=value;}
    pub fn f_pwshPath(&self)->super::Reader<super::M_get, super::MaybeUndefined<crate::wire::WireText>>{self.0.borrow().f_pwshPath.clone()}
    pub fn set_f_pwshPath(&self,value:super::Reader<super::M_get, super::MaybeUndefined<crate::wire::WireText>>){self.0.borrow_mut().f_pwshPath=value;}
}

