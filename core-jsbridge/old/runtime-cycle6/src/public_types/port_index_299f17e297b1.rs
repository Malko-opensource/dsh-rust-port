#![allow(non_snake_case,non_camel_case_types,dead_code)]

pub use crate::public_types::port_types_22a48cfd3f08::T_SessionHeader as T_SessionHeader;

struct D_SessionPersistenceSnapshot {
    identity: std::rc::Rc<()>,
    f_header: crate::public_types::port_types_22a48cfd3f08::T_SessionHeader,
    f_formatStatus: super::MaybeMissing<crate::public_types::S_07a40ef197f50cc87e21c1578d427ba3b77ee48463ea33fb2f4e46579c662707>,
    f_revision: crate::brands::port_revision_097bf29a9845::T_SessionPersistenceRevision,
    f_eventCount: super::MaybeMissing<f64>,
    f_sizeBytes: super::MaybeMissing<f64>,
    f_location: super::MaybeMissing<crate::public_types::port_errors_9433e41f428d::T_SessionLocation>,
}
#[derive(Clone)] pub struct T_SessionPersistenceSnapshot(std::rc::Rc<std::cell::RefCell<D_SessionPersistenceSnapshot>>);
impl T_SessionPersistenceSnapshot {
    pub fn new(f_header: crate::public_types::port_types_22a48cfd3f08::T_SessionHeader, f_formatStatus: super::MaybeMissing<crate::public_types::S_07a40ef197f50cc87e21c1578d427ba3b77ee48463ea33fb2f4e46579c662707>, f_revision: crate::brands::port_revision_097bf29a9845::T_SessionPersistenceRevision, f_eventCount: super::MaybeMissing<f64>, f_sizeBytes: super::MaybeMissing<f64>, f_location: super::MaybeMissing<crate::public_types::port_errors_9433e41f428d::T_SessionLocation>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_SessionPersistenceSnapshot{identity: std::rc::Rc::new(()), f_header, f_formatStatus, f_revision, f_eventCount, f_sizeBytes, f_location})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_header(&self)->crate::public_types::port_types_22a48cfd3f08::T_SessionHeader{self.0.borrow().f_header.clone()}
    pub fn f_formatStatus(&self)->super::MaybeMissing<crate::public_types::S_07a40ef197f50cc87e21c1578d427ba3b77ee48463ea33fb2f4e46579c662707>{self.0.borrow().f_formatStatus.clone()}
    pub fn f_revision(&self)->crate::brands::port_revision_097bf29a9845::T_SessionPersistenceRevision{self.0.borrow().f_revision.clone()}
    pub fn f_eventCount(&self)->super::MaybeMissing<f64>{self.0.borrow().f_eventCount.clone()}
    pub fn f_sizeBytes(&self)->super::MaybeMissing<f64>{self.0.borrow().f_sizeBytes.clone()}
    pub fn f_location(&self)->super::MaybeMissing<crate::public_types::port_errors_9433e41f428d::T_SessionLocation>{self.0.borrow().f_location.clone()}
}
pub struct F_SessionPersistenceSnapshot {
    f_header: super::Snapshot<crate::public_types::port_types_22a48cfd3f08::F_SessionHeader>,
    f_formatStatus: super::MaybeMissing<crate::public_types::S_07a40ef197f50cc87e21c1578d427ba3b77ee48463ea33fb2f4e46579c662707>,
    f_revision: crate::brands::port_revision_097bf29a9845::T_SessionPersistenceRevision,
    f_eventCount: super::MaybeMissing<f64>,
    f_sizeBytes: super::MaybeMissing<f64>,
    f_location: super::MaybeMissing<super::Snapshot<crate::public_types::port_errors_9433e41f428d::F_SessionLocation>>,
}
impl F_SessionPersistenceSnapshot {
    pub fn new(f_header: super::Snapshot<crate::public_types::port_types_22a48cfd3f08::F_SessionHeader>, f_formatStatus: super::MaybeMissing<crate::public_types::S_07a40ef197f50cc87e21c1578d427ba3b77ee48463ea33fb2f4e46579c662707>, f_revision: crate::brands::port_revision_097bf29a9845::T_SessionPersistenceRevision, f_eventCount: super::MaybeMissing<f64>, f_sizeBytes: super::MaybeMissing<f64>, f_location: super::MaybeMissing<super::Snapshot<crate::public_types::port_errors_9433e41f428d::F_SessionLocation>>)->Self{Self{f_header, f_formatStatus, f_revision, f_eventCount, f_sizeBytes, f_location}}
    pub fn f_header(&self)->&super::Snapshot<crate::public_types::port_types_22a48cfd3f08::F_SessionHeader>{&self.f_header}
    pub fn f_formatStatus(&self)->&super::MaybeMissing<crate::public_types::S_07a40ef197f50cc87e21c1578d427ba3b77ee48463ea33fb2f4e46579c662707>{&self.f_formatStatus}
    pub fn f_revision(&self)->&crate::brands::port_revision_097bf29a9845::T_SessionPersistenceRevision{&self.f_revision}
    pub fn f_eventCount(&self)->&super::MaybeMissing<f64>{&self.f_eventCount}
    pub fn f_sizeBytes(&self)->&super::MaybeMissing<f64>{&self.f_sizeBytes}
    pub fn f_location(&self)->&super::MaybeMissing<super::Snapshot<crate::public_types::port_errors_9433e41f428d::F_SessionLocation>>{&self.f_location}
}

struct D_SessionStorageMetadata {
    identity: std::rc::Rc<()>,
    f_meta: crate::public_types::port_types_22a48cfd3f08::T_SessionHeader,
    f_inheritedEventCount: crate::brands::port_types_22a48cfd3f08::T_SessionLogOffset,
}
#[derive(Clone)] pub struct T_SessionStorageMetadata(std::rc::Rc<std::cell::RefCell<D_SessionStorageMetadata>>);
impl T_SessionStorageMetadata {
    pub fn new(f_meta: crate::public_types::port_types_22a48cfd3f08::T_SessionHeader, f_inheritedEventCount: crate::brands::port_types_22a48cfd3f08::T_SessionLogOffset)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_SessionStorageMetadata{identity: std::rc::Rc::new(()), f_meta, f_inheritedEventCount})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_meta(&self)->crate::public_types::port_types_22a48cfd3f08::T_SessionHeader{self.0.borrow().f_meta.clone()}
    pub fn f_inheritedEventCount(&self)->crate::brands::port_types_22a48cfd3f08::T_SessionLogOffset{self.0.borrow().f_inheritedEventCount.clone()}
}
pub struct F_SessionStorageMetadata {
    f_meta: super::Snapshot<crate::public_types::port_types_22a48cfd3f08::F_SessionHeader>,
    f_inheritedEventCount: crate::brands::port_types_22a48cfd3f08::T_SessionLogOffset,
}
impl F_SessionStorageMetadata {
    pub fn new(f_meta: super::Snapshot<crate::public_types::port_types_22a48cfd3f08::F_SessionHeader>, f_inheritedEventCount: crate::brands::port_types_22a48cfd3f08::T_SessionLogOffset)->Self{Self{f_meta, f_inheritedEventCount}}
    pub fn f_meta(&self)->&super::Snapshot<crate::public_types::port_types_22a48cfd3f08::F_SessionHeader>{&self.f_meta}
    pub fn f_inheritedEventCount(&self)->&crate::brands::port_types_22a48cfd3f08::T_SessionLogOffset{&self.f_inheritedEventCount}
}

