#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_VersionedSessionState {
    identity: std::rc::Rc<()>,
    f_state: crate::public_types::port_types_bff8ad47a5fd::T_SessionState,
    f_revision: f64,
}
#[derive(Clone)] pub struct T_VersionedSessionState(std::rc::Rc<std::cell::RefCell<D_VersionedSessionState>>);
impl T_VersionedSessionState {
    pub fn new(f_state: crate::public_types::port_types_bff8ad47a5fd::T_SessionState, f_revision: f64)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_VersionedSessionState{identity: std::rc::Rc::new(()), f_state, f_revision})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_state(&self)->crate::public_types::port_types_bff8ad47a5fd::T_SessionState{self.0.borrow().f_state.clone()}
    pub fn set_f_state(&self,value:crate::public_types::port_types_bff8ad47a5fd::T_SessionState){self.0.borrow_mut().f_state=value;}
    pub fn f_revision(&self)->f64{self.0.borrow().f_revision.clone()}
    pub fn set_f_revision(&self,value:f64){self.0.borrow_mut().f_revision=value;}
}

