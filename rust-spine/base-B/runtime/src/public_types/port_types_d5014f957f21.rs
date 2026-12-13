#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct B_N_DingtalkAccountState_1 {
    identity: std::rc::Rc<()>,
    f_state: crate::public_types::S_5c8bbba31171835a80157c53737fc2fb926409435b04b18f6d260f3dbe47dbb7,
}
#[derive(Clone)] pub struct N_DingtalkAccountState_1(std::rc::Rc<std::cell::RefCell<B_N_DingtalkAccountState_1>>);
impl N_DingtalkAccountState_1 {
    pub fn new(f_state: crate::public_types::S_5c8bbba31171835a80157c53737fc2fb926409435b04b18f6d260f3dbe47dbb7)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_DingtalkAccountState_1{identity: std::rc::Rc::new(()), f_state})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_state(&self)->crate::public_types::S_5c8bbba31171835a80157c53737fc2fb926409435b04b18f6d260f3dbe47dbb7{self.0.borrow().f_state.clone()}
}
pub struct Z_N_DingtalkAccountState_1 {
    f_state: crate::public_types::S_5c8bbba31171835a80157c53737fc2fb926409435b04b18f6d260f3dbe47dbb7,
}
impl Z_N_DingtalkAccountState_1 {
    pub fn new(f_state: crate::public_types::S_5c8bbba31171835a80157c53737fc2fb926409435b04b18f6d260f3dbe47dbb7)->Self{Self{f_state}}
    pub fn f_state(&self)->&crate::public_types::S_5c8bbba31171835a80157c53737fc2fb926409435b04b18f6d260f3dbe47dbb7{&self.f_state}
}

struct B_N_DingtalkAccountState_2 {
    identity: std::rc::Rc<()>,
    f_state: crate::public_types::S_d6e918027411c79829b57c11da84f94ee73503710f782ed88d15a3b2e34ee251,
    f_userName: super::MaybeMissing<crate::wire::WireText>,
    f_corpName: super::MaybeMissing<crate::wire::WireText>,
}
#[derive(Clone)] pub struct N_DingtalkAccountState_2(std::rc::Rc<std::cell::RefCell<B_N_DingtalkAccountState_2>>);
impl N_DingtalkAccountState_2 {
    pub fn new(f_state: crate::public_types::S_d6e918027411c79829b57c11da84f94ee73503710f782ed88d15a3b2e34ee251, f_userName: super::MaybeMissing<crate::wire::WireText>, f_corpName: super::MaybeMissing<crate::wire::WireText>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_DingtalkAccountState_2{identity: std::rc::Rc::new(()), f_state, f_userName, f_corpName})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_state(&self)->crate::public_types::S_d6e918027411c79829b57c11da84f94ee73503710f782ed88d15a3b2e34ee251{self.0.borrow().f_state.clone()}
    pub fn f_userName(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_userName.clone()}
    pub fn f_corpName(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_corpName.clone()}
}
pub struct Z_N_DingtalkAccountState_2 {
    f_state: crate::public_types::S_d6e918027411c79829b57c11da84f94ee73503710f782ed88d15a3b2e34ee251,
    f_userName: super::MaybeMissing<crate::wire::WireText>,
    f_corpName: super::MaybeMissing<crate::wire::WireText>,
}
impl Z_N_DingtalkAccountState_2 {
    pub fn new(f_state: crate::public_types::S_d6e918027411c79829b57c11da84f94ee73503710f782ed88d15a3b2e34ee251, f_userName: super::MaybeMissing<crate::wire::WireText>, f_corpName: super::MaybeMissing<crate::wire::WireText>)->Self{Self{f_state, f_userName, f_corpName}}
    pub fn f_state(&self)->&crate::public_types::S_d6e918027411c79829b57c11da84f94ee73503710f782ed88d15a3b2e34ee251{&self.f_state}
    pub fn f_userName(&self)->&super::MaybeMissing<crate::wire::WireText>{&self.f_userName}
    pub fn f_corpName(&self)->&super::MaybeMissing<crate::wire::WireText>{&self.f_corpName}
}

#[derive(Clone)] pub enum U_DingtalkAccountState_0 { V0(crate::public_types::port_types_d5014f957f21::N_DingtalkAccountState_1), V1(crate::public_types::port_types_d5014f957f21::N_DingtalkAccountState_2) }

pub enum R_U_DingtalkAccountState_0 { V0(super::Snapshot<crate::public_types::port_types_d5014f957f21::Z_N_DingtalkAccountState_1>), V1(super::Snapshot<crate::public_types::port_types_d5014f957f21::Z_N_DingtalkAccountState_2>) }

pub type T_DingtalkAccountState = crate::public_types::port_types_d5014f957f21::U_DingtalkAccountState_0;

pub type T_DingtalkState = crate::public_types::port_types_77867c68700d::G_e71857ffe3bcdb8e5f89f6fb425823968a2fadd6807d4615dc23de01558cbda2;

pub use crate::contracts::port_types_d5014f957f21::T_DingtalkOperationKind as T_DingtalkOperationKind;

pub use crate::contracts::port_types_d5014f957f21::T_DingtalkPhase as T_DingtalkPhase;

pub use crate::contracts::port_types_d5014f957f21::T_DingtalkCommand as T_DingtalkCommand;

