#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_SessionHeader {
    identity: std::rc::Rc<()>,
    f_version: super::LiteralNumber<0x4010000000000000>,
    f_id: crate::brands::port_types_22a48cfd3f08::T_SessionId,
    f_createdAt: f64,
    f_cwd: super::MaybeMissing<crate::wire::WireText>,
    f_parentSession: super::MaybeMissing<crate::brands::port_types_22a48cfd3f08::T_SessionId>,
    f_isSeeded: bool,
    f_origin: super::MaybeMissing<crate::contracts::port_types_22a48cfd3f08::T_SessionOrigin>,
    f_delegationDepth: super::MaybeMissing<f64>,
    f_agentPreset: super::MaybeMissing<crate::wire::WireText>,
}
#[derive(Clone)] pub struct T_SessionHeader(std::rc::Rc<std::cell::RefCell<D_SessionHeader>>);
impl T_SessionHeader {
    pub fn new(f_version: super::LiteralNumber<0x4010000000000000>, f_id: crate::brands::port_types_22a48cfd3f08::T_SessionId, f_createdAt: f64, f_cwd: super::MaybeMissing<crate::wire::WireText>, f_parentSession: super::MaybeMissing<crate::brands::port_types_22a48cfd3f08::T_SessionId>, f_isSeeded: bool, f_origin: super::MaybeMissing<crate::contracts::port_types_22a48cfd3f08::T_SessionOrigin>, f_delegationDepth: super::MaybeMissing<f64>, f_agentPreset: super::MaybeMissing<crate::wire::WireText>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_SessionHeader{identity: std::rc::Rc::new(()), f_version, f_id, f_createdAt, f_cwd, f_parentSession, f_isSeeded, f_origin, f_delegationDepth, f_agentPreset})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_version(&self)->super::LiteralNumber<0x4010000000000000>{self.0.borrow().f_version.clone()}
    pub fn f_id(&self)->crate::brands::port_types_22a48cfd3f08::T_SessionId{self.0.borrow().f_id.clone()}
    pub fn f_createdAt(&self)->f64{self.0.borrow().f_createdAt.clone()}
    pub fn f_cwd(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_cwd.clone()}
    pub fn f_parentSession(&self)->super::MaybeMissing<crate::brands::port_types_22a48cfd3f08::T_SessionId>{self.0.borrow().f_parentSession.clone()}
    pub fn f_isSeeded(&self)->bool{self.0.borrow().f_isSeeded.clone()}
    pub fn f_origin(&self)->super::MaybeMissing<crate::contracts::port_types_22a48cfd3f08::T_SessionOrigin>{self.0.borrow().f_origin.clone()}
    pub fn f_delegationDepth(&self)->super::MaybeMissing<f64>{self.0.borrow().f_delegationDepth.clone()}
    pub fn f_agentPreset(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_agentPreset.clone()}
}
pub struct F_SessionHeader {
    f_version: super::LiteralNumber<0x4010000000000000>,
    f_id: crate::brands::port_types_22a48cfd3f08::T_SessionId,
    f_createdAt: f64,
    f_cwd: super::MaybeMissing<crate::wire::WireText>,
    f_parentSession: super::MaybeMissing<crate::brands::port_types_22a48cfd3f08::T_SessionId>,
    f_isSeeded: bool,
    f_origin: super::MaybeMissing<crate::contracts::port_types_22a48cfd3f08::T_SessionOrigin>,
    f_delegationDepth: super::MaybeMissing<f64>,
    f_agentPreset: super::MaybeMissing<crate::wire::WireText>,
}
impl F_SessionHeader {
    pub fn new(f_version: super::LiteralNumber<0x4010000000000000>, f_id: crate::brands::port_types_22a48cfd3f08::T_SessionId, f_createdAt: f64, f_cwd: super::MaybeMissing<crate::wire::WireText>, f_parentSession: super::MaybeMissing<crate::brands::port_types_22a48cfd3f08::T_SessionId>, f_isSeeded: bool, f_origin: super::MaybeMissing<crate::contracts::port_types_22a48cfd3f08::T_SessionOrigin>, f_delegationDepth: super::MaybeMissing<f64>, f_agentPreset: super::MaybeMissing<crate::wire::WireText>)->Self{Self{f_version, f_id, f_createdAt, f_cwd, f_parentSession, f_isSeeded, f_origin, f_delegationDepth, f_agentPreset}}
    pub fn f_version(&self)->&super::LiteralNumber<0x4010000000000000>{&self.f_version}
    pub fn f_id(&self)->&crate::brands::port_types_22a48cfd3f08::T_SessionId{&self.f_id}
    pub fn f_createdAt(&self)->&f64{&self.f_createdAt}
    pub fn f_cwd(&self)->&super::MaybeMissing<crate::wire::WireText>{&self.f_cwd}
    pub fn f_parentSession(&self)->&super::MaybeMissing<crate::brands::port_types_22a48cfd3f08::T_SessionId>{&self.f_parentSession}
    pub fn f_isSeeded(&self)->&bool{&self.f_isSeeded}
    pub fn f_origin(&self)->&super::MaybeMissing<crate::contracts::port_types_22a48cfd3f08::T_SessionOrigin>{&self.f_origin}
    pub fn f_delegationDepth(&self)->&super::MaybeMissing<f64>{&self.f_delegationDepth}
    pub fn f_agentPreset(&self)->&super::MaybeMissing<crate::wire::WireText>{&self.f_agentPreset}
}

pub type T_OptionalSessionSeq = super::Nullable<crate::brands::port_types_22a48cfd3f08::T_SessionSeq>;

