#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_ListedSession {
    identity: std::rc::Rc<()>,
    f_id: crate::brands::port_types_22a48cfd3f08::T_SessionId,
    f_urls: super::MaybeUndefined<super::ReadonlyArray<crate::wire::WireText>>,
}
#[derive(Clone)] pub struct T_ListedSession(std::rc::Rc<std::cell::RefCell<D_ListedSession>>);
impl T_ListedSession {
    pub fn new(f_id: crate::brands::port_types_22a48cfd3f08::T_SessionId, f_urls: super::MaybeUndefined<super::ReadonlyArray<crate::wire::WireText>>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ListedSession{identity: std::rc::Rc::new(()), f_id, f_urls})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_id(&self)->crate::brands::port_types_22a48cfd3f08::T_SessionId{self.0.borrow().f_id.clone()}
    pub fn f_urls(&self)->super::MaybeUndefined<super::ReadonlyArray<crate::wire::WireText>>{self.0.borrow().f_urls.clone()}
}
pub struct F_ListedSession {
    f_id: crate::brands::port_types_22a48cfd3f08::T_SessionId,
    f_urls: super::MaybeUndefined<super::FrozenArray<crate::wire::WireText>>,
}
impl F_ListedSession {
    pub fn new(f_id: crate::brands::port_types_22a48cfd3f08::T_SessionId, f_urls: super::MaybeUndefined<super::FrozenArray<crate::wire::WireText>>)->Self{Self{f_id, f_urls}}
    pub fn f_id(&self)->&crate::brands::port_types_22a48cfd3f08::T_SessionId{&self.f_id}
    pub fn f_urls(&self)->&super::MaybeUndefined<super::FrozenArray<crate::wire::WireText>>{&self.f_urls}
}

