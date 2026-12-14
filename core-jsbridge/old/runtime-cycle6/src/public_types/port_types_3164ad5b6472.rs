#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct B_N_FeishuAccountState_1 {
    identity: std::rc::Rc<()>,
    f_state: crate::public_types::S_d088e8445eb19180db274428cc0f99ffb7335ee88461bcd11597821246346a9a,
}
#[derive(Clone)] pub struct N_FeishuAccountState_1(std::rc::Rc<std::cell::RefCell<B_N_FeishuAccountState_1>>);
impl N_FeishuAccountState_1 {
    pub fn new(f_state: crate::public_types::S_d088e8445eb19180db274428cc0f99ffb7335ee88461bcd11597821246346a9a)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_FeishuAccountState_1{identity: std::rc::Rc::new(()), f_state})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_state(&self)->crate::public_types::S_d088e8445eb19180db274428cc0f99ffb7335ee88461bcd11597821246346a9a{self.0.borrow().f_state.clone()}
}
pub struct Z_N_FeishuAccountState_1 {
    f_state: crate::public_types::S_d088e8445eb19180db274428cc0f99ffb7335ee88461bcd11597821246346a9a,
}
impl Z_N_FeishuAccountState_1 {
    pub fn new(f_state: crate::public_types::S_d088e8445eb19180db274428cc0f99ffb7335ee88461bcd11597821246346a9a)->Self{Self{f_state}}
    pub fn f_state(&self)->&crate::public_types::S_d088e8445eb19180db274428cc0f99ffb7335ee88461bcd11597821246346a9a{&self.f_state}
}

struct B_N_FeishuAccountState_2 {
    identity: std::rc::Rc<()>,
    f_state: crate::public_types::S_cce7806ebea2aaa2f59633463f53d6582c817a3d0a516cd385857167273fafd8,
    f_appId: crate::brands::port_types_3164ad5b6472::T_FeishuAppId,
}
#[derive(Clone)] pub struct N_FeishuAccountState_2(std::rc::Rc<std::cell::RefCell<B_N_FeishuAccountState_2>>);
impl N_FeishuAccountState_2 {
    pub fn new(f_state: crate::public_types::S_cce7806ebea2aaa2f59633463f53d6582c817a3d0a516cd385857167273fafd8, f_appId: crate::brands::port_types_3164ad5b6472::T_FeishuAppId)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_FeishuAccountState_2{identity: std::rc::Rc::new(()), f_state, f_appId})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_state(&self)->crate::public_types::S_cce7806ebea2aaa2f59633463f53d6582c817a3d0a516cd385857167273fafd8{self.0.borrow().f_state.clone()}
    pub fn f_appId(&self)->crate::brands::port_types_3164ad5b6472::T_FeishuAppId{self.0.borrow().f_appId.clone()}
}
pub struct Z_N_FeishuAccountState_2 {
    f_state: crate::public_types::S_cce7806ebea2aaa2f59633463f53d6582c817a3d0a516cd385857167273fafd8,
    f_appId: crate::brands::port_types_3164ad5b6472::T_FeishuAppId,
}
impl Z_N_FeishuAccountState_2 {
    pub fn new(f_state: crate::public_types::S_cce7806ebea2aaa2f59633463f53d6582c817a3d0a516cd385857167273fafd8, f_appId: crate::brands::port_types_3164ad5b6472::T_FeishuAppId)->Self{Self{f_state, f_appId}}
    pub fn f_state(&self)->&crate::public_types::S_cce7806ebea2aaa2f59633463f53d6582c817a3d0a516cd385857167273fafd8{&self.f_state}
    pub fn f_appId(&self)->&crate::brands::port_types_3164ad5b6472::T_FeishuAppId{&self.f_appId}
}

struct B_N_FeishuAccountState_3 {
    identity: std::rc::Rc<()>,
    f_state: crate::public_types::S_d6e918027411c79829b57c11da84f94ee73503710f782ed88d15a3b2e34ee251,
    f_appId: crate::brands::port_types_3164ad5b6472::T_FeishuAppId,
    f_userName: super::MaybeMissing<crate::wire::WireText>,
}
#[derive(Clone)] pub struct N_FeishuAccountState_3(std::rc::Rc<std::cell::RefCell<B_N_FeishuAccountState_3>>);
impl N_FeishuAccountState_3 {
    pub fn new(f_state: crate::public_types::S_d6e918027411c79829b57c11da84f94ee73503710f782ed88d15a3b2e34ee251, f_appId: crate::brands::port_types_3164ad5b6472::T_FeishuAppId, f_userName: super::MaybeMissing<crate::wire::WireText>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_FeishuAccountState_3{identity: std::rc::Rc::new(()), f_state, f_appId, f_userName})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_state(&self)->crate::public_types::S_d6e918027411c79829b57c11da84f94ee73503710f782ed88d15a3b2e34ee251{self.0.borrow().f_state.clone()}
    pub fn f_appId(&self)->crate::brands::port_types_3164ad5b6472::T_FeishuAppId{self.0.borrow().f_appId.clone()}
    pub fn f_userName(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_userName.clone()}
}
pub struct Z_N_FeishuAccountState_3 {
    f_state: crate::public_types::S_d6e918027411c79829b57c11da84f94ee73503710f782ed88d15a3b2e34ee251,
    f_appId: crate::brands::port_types_3164ad5b6472::T_FeishuAppId,
    f_userName: super::MaybeMissing<crate::wire::WireText>,
}
impl Z_N_FeishuAccountState_3 {
    pub fn new(f_state: crate::public_types::S_d6e918027411c79829b57c11da84f94ee73503710f782ed88d15a3b2e34ee251, f_appId: crate::brands::port_types_3164ad5b6472::T_FeishuAppId, f_userName: super::MaybeMissing<crate::wire::WireText>)->Self{Self{f_state, f_appId, f_userName}}
    pub fn f_state(&self)->&crate::public_types::S_d6e918027411c79829b57c11da84f94ee73503710f782ed88d15a3b2e34ee251{&self.f_state}
    pub fn f_appId(&self)->&crate::brands::port_types_3164ad5b6472::T_FeishuAppId{&self.f_appId}
    pub fn f_userName(&self)->&super::MaybeMissing<crate::wire::WireText>{&self.f_userName}
}

#[derive(Clone)] pub enum U_FeishuAccountState_0 { V0(crate::public_types::port_types_3164ad5b6472::N_FeishuAccountState_1), V1(crate::public_types::port_types_3164ad5b6472::N_FeishuAccountState_2), V2(crate::public_types::port_types_3164ad5b6472::N_FeishuAccountState_3) }

pub enum R_U_FeishuAccountState_0 { V0(super::Snapshot<crate::public_types::port_types_3164ad5b6472::Z_N_FeishuAccountState_1>), V1(super::Snapshot<crate::public_types::port_types_3164ad5b6472::Z_N_FeishuAccountState_2>), V2(super::Snapshot<crate::public_types::port_types_3164ad5b6472::Z_N_FeishuAccountState_3>) }

pub type T_FeishuAccountState = crate::public_types::port_types_3164ad5b6472::U_FeishuAccountState_0;

pub type T_FeishuState = crate::public_types::port_types_77867c68700d::G_21795d946547ee2cee13694269d393d956178519c9880fd707241b8dc2d35d3e;

pub use crate::brands::port_types_3164ad5b6472::T_FeishuAppId as T_FeishuAppId;

pub use crate::contracts::port_types_3164ad5b6472::T_FeishuOperationKind as T_FeishuOperationKind;

pub use crate::contracts::port_types_3164ad5b6472::T_FeishuPhase as T_FeishuPhase;

pub use crate::contracts::port_types_3164ad5b6472::T_FeishuCommand as T_FeishuCommand;

