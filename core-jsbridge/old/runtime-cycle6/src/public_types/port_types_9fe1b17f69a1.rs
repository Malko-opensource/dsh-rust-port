#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_WecomAccountState {
    identity: std::rc::Rc<()>,
    f_state: crate::public_types::S_2924b5fc5d1908f8d544bddbf19dabc6fef0f7830efe9f43ed34edab45e8cac4,
    f_botId: super::MaybeMissing<crate::wire::WireText>,
}
#[derive(Clone)] pub struct T_WecomAccountState(std::rc::Rc<std::cell::RefCell<D_WecomAccountState>>);
impl T_WecomAccountState {
    pub fn new(f_state: crate::public_types::S_2924b5fc5d1908f8d544bddbf19dabc6fef0f7830efe9f43ed34edab45e8cac4, f_botId: super::MaybeMissing<crate::wire::WireText>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_WecomAccountState{identity: std::rc::Rc::new(()), f_state, f_botId})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_state(&self)->crate::public_types::S_2924b5fc5d1908f8d544bddbf19dabc6fef0f7830efe9f43ed34edab45e8cac4{self.0.borrow().f_state.clone()}
    pub fn f_botId(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_botId.clone()}
}
pub struct F_WecomAccountState {
    f_state: crate::public_types::S_2924b5fc5d1908f8d544bddbf19dabc6fef0f7830efe9f43ed34edab45e8cac4,
    f_botId: super::MaybeMissing<crate::wire::WireText>,
}
impl F_WecomAccountState {
    pub fn new(f_state: crate::public_types::S_2924b5fc5d1908f8d544bddbf19dabc6fef0f7830efe9f43ed34edab45e8cac4, f_botId: super::MaybeMissing<crate::wire::WireText>)->Self{Self{f_state, f_botId}}
    pub fn f_state(&self)->&crate::public_types::S_2924b5fc5d1908f8d544bddbf19dabc6fef0f7830efe9f43ed34edab45e8cac4{&self.f_state}
    pub fn f_botId(&self)->&super::MaybeMissing<crate::wire::WireText>{&self.f_botId}
}

pub type T_WecomState = crate::public_types::port_types_77867c68700d::G_e90e3cf676ed7f63406360b39b17d304094a5bdfd36890e20224eaba239bdc3f;

pub use crate::contracts::port_types_9fe1b17f69a1::T_WecomOperationKind as T_WecomOperationKind;

pub use crate::contracts::port_types_9fe1b17f69a1::T_WecomPhase as T_WecomPhase;

pub use crate::contracts::port_types_9fe1b17f69a1::T_WecomCommand as T_WecomCommand;

