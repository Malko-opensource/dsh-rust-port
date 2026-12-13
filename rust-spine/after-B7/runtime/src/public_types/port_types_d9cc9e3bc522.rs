#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct B_N_TencentMeetingAccountState_1 {
    identity: std::rc::Rc<()>,
    f_state: crate::public_types::S_5c8bbba31171835a80157c53737fc2fb926409435b04b18f6d260f3dbe47dbb7,
}
#[derive(Clone)] pub struct N_TencentMeetingAccountState_1(std::rc::Rc<std::cell::RefCell<B_N_TencentMeetingAccountState_1>>);
impl N_TencentMeetingAccountState_1 {
    pub fn new(f_state: crate::public_types::S_5c8bbba31171835a80157c53737fc2fb926409435b04b18f6d260f3dbe47dbb7)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_TencentMeetingAccountState_1{identity: std::rc::Rc::new(()), f_state})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_state(&self)->crate::public_types::S_5c8bbba31171835a80157c53737fc2fb926409435b04b18f6d260f3dbe47dbb7{self.0.borrow().f_state.clone()}
}
pub struct Z_N_TencentMeetingAccountState_1 {
    f_state: crate::public_types::S_5c8bbba31171835a80157c53737fc2fb926409435b04b18f6d260f3dbe47dbb7,
}
impl Z_N_TencentMeetingAccountState_1 {
    pub fn new(f_state: crate::public_types::S_5c8bbba31171835a80157c53737fc2fb926409435b04b18f6d260f3dbe47dbb7)->Self{Self{f_state}}
    pub fn f_state(&self)->&crate::public_types::S_5c8bbba31171835a80157c53737fc2fb926409435b04b18f6d260f3dbe47dbb7{&self.f_state}
}

struct B_N_TencentMeetingAccountState_2 {
    identity: std::rc::Rc<()>,
    f_state: crate::public_types::S_d6e918027411c79829b57c11da84f94ee73503710f782ed88d15a3b2e34ee251,
    f_userName: crate::wire::WireText,
}
#[derive(Clone)] pub struct N_TencentMeetingAccountState_2(std::rc::Rc<std::cell::RefCell<B_N_TencentMeetingAccountState_2>>);
impl N_TencentMeetingAccountState_2 {
    pub fn new(f_state: crate::public_types::S_d6e918027411c79829b57c11da84f94ee73503710f782ed88d15a3b2e34ee251, f_userName: crate::wire::WireText)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_TencentMeetingAccountState_2{identity: std::rc::Rc::new(()), f_state, f_userName})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_state(&self)->crate::public_types::S_d6e918027411c79829b57c11da84f94ee73503710f782ed88d15a3b2e34ee251{self.0.borrow().f_state.clone()}
    pub fn f_userName(&self)->crate::wire::WireText{self.0.borrow().f_userName.clone()}
}
pub struct Z_N_TencentMeetingAccountState_2 {
    f_state: crate::public_types::S_d6e918027411c79829b57c11da84f94ee73503710f782ed88d15a3b2e34ee251,
    f_userName: crate::wire::WireText,
}
impl Z_N_TencentMeetingAccountState_2 {
    pub fn new(f_state: crate::public_types::S_d6e918027411c79829b57c11da84f94ee73503710f782ed88d15a3b2e34ee251, f_userName: crate::wire::WireText)->Self{Self{f_state, f_userName}}
    pub fn f_state(&self)->&crate::public_types::S_d6e918027411c79829b57c11da84f94ee73503710f782ed88d15a3b2e34ee251{&self.f_state}
    pub fn f_userName(&self)->&crate::wire::WireText{&self.f_userName}
}

#[derive(Clone)] pub enum U_TencentMeetingAccountState_0 { V0(crate::public_types::port_types_d9cc9e3bc522::N_TencentMeetingAccountState_1), V1(crate::public_types::port_types_d9cc9e3bc522::N_TencentMeetingAccountState_2) }

pub enum R_U_TencentMeetingAccountState_0 { V0(super::Snapshot<crate::public_types::port_types_d9cc9e3bc522::Z_N_TencentMeetingAccountState_1>), V1(super::Snapshot<crate::public_types::port_types_d9cc9e3bc522::Z_N_TencentMeetingAccountState_2>) }

pub type T_TencentMeetingAccountState = crate::public_types::port_types_d9cc9e3bc522::U_TencentMeetingAccountState_0;

pub type T_TencentMeetingState = crate::public_types::port_types_77867c68700d::G_2c32de3feceecad8cf8aa1d9623ea7429ee498d5be48a1dffcbab4f1987fb75e;

pub use crate::contracts::port_types_d9cc9e3bc522::T_TencentMeetingOperationKind as T_TencentMeetingOperationKind;

pub use crate::contracts::port_types_d9cc9e3bc522::T_TencentMeetingPhase as T_TencentMeetingPhase;

pub use crate::contracts::port_types_d9cc9e3bc522::T_TencentMeetingCommand as T_TencentMeetingCommand;

