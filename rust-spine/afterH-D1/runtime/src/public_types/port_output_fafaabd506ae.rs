#![allow(non_snake_case,non_camel_case_types,dead_code)]

pub type T_SpillFailureReporter = super::NativeCallable<super::Unknown, (super::Unknown, crate::wire::WireText,), Vec<super::Unknown>, super::IgnoredReturn>;

struct D_SpillOptions {
    identity: std::rc::Rc<()>,
    f_maxBytes: f64,
    f_dir: crate::wire::WireText,
    f_onFailure: crate::public_types::port_output_fafaabd506ae::T_SpillFailureReporter,
}
#[derive(Clone)] pub struct T_SpillOptions(std::rc::Rc<std::cell::RefCell<D_SpillOptions>>);
impl T_SpillOptions {
    pub fn new(f_maxBytes: f64, f_dir: crate::wire::WireText, f_onFailure: crate::public_types::port_output_fafaabd506ae::T_SpillFailureReporter)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_SpillOptions{identity: std::rc::Rc::new(()), f_maxBytes, f_dir, f_onFailure})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_maxBytes(&self)->f64{self.0.borrow().f_maxBytes.clone()}
    pub fn set_f_maxBytes(&self,value:f64){self.0.borrow_mut().f_maxBytes=value;}
    pub fn f_dir(&self)->crate::wire::WireText{self.0.borrow().f_dir.clone()}
    pub fn set_f_dir(&self,value:crate::wire::WireText){self.0.borrow_mut().f_dir=value;}
    pub fn f_onFailure(&self)->crate::public_types::port_output_fafaabd506ae::T_SpillFailureReporter{self.0.borrow().f_onFailure.clone()}
    pub fn set_f_onFailure(&self,value:crate::public_types::port_output_fafaabd506ae::T_SpillFailureReporter){self.0.borrow_mut().f_onFailure=value;}
}

struct D_ManagedProcessBinding {
    identity: std::rc::Rc<()>,
    f_spillDir: crate::wire::WireText,
    f_onSpillFailure: crate::public_types::port_output_fafaabd506ae::T_SpillFailureReporter,
}
#[derive(Clone)] pub struct T_ManagedProcessBinding(std::rc::Rc<std::cell::RefCell<D_ManagedProcessBinding>>);
impl T_ManagedProcessBinding {
    pub fn new(f_spillDir: crate::wire::WireText, f_onSpillFailure: crate::public_types::port_output_fafaabd506ae::T_SpillFailureReporter)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ManagedProcessBinding{identity: std::rc::Rc::new(()), f_spillDir, f_onSpillFailure})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_spillDir(&self)->crate::wire::WireText{self.0.borrow().f_spillDir.clone()}
    pub fn set_f_spillDir(&self,value:crate::wire::WireText){self.0.borrow_mut().f_spillDir=value;}
    pub fn f_onSpillFailure(&self)->crate::public_types::port_output_fafaabd506ae::T_SpillFailureReporter{self.0.borrow().f_onSpillFailure.clone()}
    pub fn set_f_onSpillFailure(&self,value:crate::public_types::port_output_fafaabd506ae::T_SpillFailureReporter){self.0.borrow_mut().f_onSpillFailure=value;}
}

