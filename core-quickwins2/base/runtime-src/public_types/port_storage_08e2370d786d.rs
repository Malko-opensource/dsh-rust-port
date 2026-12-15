#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_PendingSession {
    identity: std::rc::Rc<()>,
    f_header: crate::public_types::port_types_22a48cfd3f08::T_SessionHeader,
    f_revision: crate::brands::port_revision_097bf29a9845::T_SessionPersistenceRevision,
    f_inheritedEventCount: crate::brands::port_types_22a48cfd3f08::T_SessionLogOffset,
}
#[derive(Clone)] pub struct T_PendingSession(std::rc::Rc<std::cell::RefCell<D_PendingSession>>);
impl T_PendingSession {
    pub fn new(f_header: crate::public_types::port_types_22a48cfd3f08::T_SessionHeader, f_revision: crate::brands::port_revision_097bf29a9845::T_SessionPersistenceRevision, f_inheritedEventCount: crate::brands::port_types_22a48cfd3f08::T_SessionLogOffset)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_PendingSession{identity: std::rc::Rc::new(()), f_header, f_revision, f_inheritedEventCount})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_header(&self)->crate::public_types::port_types_22a48cfd3f08::T_SessionHeader{self.0.borrow().f_header.clone()}
    pub fn f_revision(&self)->crate::brands::port_revision_097bf29a9845::T_SessionPersistenceRevision{self.0.borrow().f_revision.clone()}
    pub fn f_inheritedEventCount(&self)->crate::brands::port_types_22a48cfd3f08::T_SessionLogOffset{self.0.borrow().f_inheritedEventCount.clone()}
}
pub struct F_PendingSession {
    f_header: super::Snapshot<crate::public_types::port_types_22a48cfd3f08::F_SessionHeader>,
    f_revision: crate::brands::port_revision_097bf29a9845::T_SessionPersistenceRevision,
    f_inheritedEventCount: crate::brands::port_types_22a48cfd3f08::T_SessionLogOffset,
}
impl F_PendingSession {
    pub fn new(f_header: super::Snapshot<crate::public_types::port_types_22a48cfd3f08::F_SessionHeader>, f_revision: crate::brands::port_revision_097bf29a9845::T_SessionPersistenceRevision, f_inheritedEventCount: crate::brands::port_types_22a48cfd3f08::T_SessionLogOffset)->Self{Self{f_header, f_revision, f_inheritedEventCount}}
    pub fn f_header(&self)->&super::Snapshot<crate::public_types::port_types_22a48cfd3f08::F_SessionHeader>{&self.f_header}
    pub fn f_revision(&self)->&crate::brands::port_revision_097bf29a9845::T_SessionPersistenceRevision{&self.f_revision}
    pub fn f_inheritedEventCount(&self)->&crate::brands::port_types_22a48cfd3f08::T_SessionLogOffset{&self.f_inheritedEventCount}
}

