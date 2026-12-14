#![allow(non_snake_case,non_camel_case_types,dead_code)]

pub type T_SessionLogUploadExclusion = super::NativeCallable<super::Unknown, (crate::public_types::port_types_222ef568d33f::T_SessionLogUploadRequest,), Vec<super::Unknown>, bool>;

struct D_SessionLogUploadRequest {
    identity: std::rc::Rc<()>,
    f_sessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId,
    f_purpose: super::MaybeMissing<crate::wire::WireText>,
}
#[derive(Clone)] pub struct T_SessionLogUploadRequest(std::rc::Rc<std::cell::RefCell<D_SessionLogUploadRequest>>);
impl T_SessionLogUploadRequest {
    pub fn new(f_sessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId, f_purpose: super::MaybeMissing<crate::wire::WireText>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_SessionLogUploadRequest{identity: std::rc::Rc::new(()), f_sessionId, f_purpose})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_sessionId(&self)->crate::brands::port_types_22a48cfd3f08::T_SessionId{self.0.borrow().f_sessionId.clone()}
    pub fn f_purpose(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_purpose.clone()}
}
pub struct F_SessionLogUploadRequest {
    f_sessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId,
    f_purpose: super::MaybeMissing<crate::wire::WireText>,
}
impl F_SessionLogUploadRequest {
    pub fn new(f_sessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId, f_purpose: super::MaybeMissing<crate::wire::WireText>)->Self{Self{f_sessionId, f_purpose}}
    pub fn f_sessionId(&self)->&crate::brands::port_types_22a48cfd3f08::T_SessionId{&self.f_sessionId}
    pub fn f_purpose(&self)->&super::MaybeMissing<crate::wire::WireText>{&self.f_purpose}
}

