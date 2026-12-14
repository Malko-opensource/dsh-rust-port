#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_ApiSessionCreateRequest {
    identity: std::rc::Rc<()>,
    f_sessionId: super::MaybeMissing<crate::brands::port_types_22a48cfd3f08::T_SessionId>,
    f_cwd: crate::wire::WireText,
    f_agentPreset: super::MaybeMissing<crate::wire::WireText>,
    f_reusable: super::NativeCallable<super::Unknown, (crate::brands::port_types_22a48cfd3f08::T_SessionId,), Vec<super::Unknown>, bool>,
}
#[derive(Clone)] pub struct T_ApiSessionCreateRequest(std::rc::Rc<std::cell::RefCell<D_ApiSessionCreateRequest>>);
impl T_ApiSessionCreateRequest {
    pub fn new(f_sessionId: super::MaybeMissing<crate::brands::port_types_22a48cfd3f08::T_SessionId>, f_cwd: crate::wire::WireText, f_agentPreset: super::MaybeMissing<crate::wire::WireText>, f_reusable: super::NativeCallable<super::Unknown, (crate::brands::port_types_22a48cfd3f08::T_SessionId,), Vec<super::Unknown>, bool>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ApiSessionCreateRequest{identity: std::rc::Rc::new(()), f_sessionId, f_cwd, f_agentPreset, f_reusable})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_sessionId(&self)->super::MaybeMissing<crate::brands::port_types_22a48cfd3f08::T_SessionId>{self.0.borrow().f_sessionId.clone()}
    pub fn f_cwd(&self)->crate::wire::WireText{self.0.borrow().f_cwd.clone()}
    pub fn f_agentPreset(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_agentPreset.clone()}
    pub fn f_reusable(&self)->super::NativeCallable<super::Unknown, (crate::brands::port_types_22a48cfd3f08::T_SessionId,), Vec<super::Unknown>, bool>{self.0.borrow().f_reusable.clone()}
}

