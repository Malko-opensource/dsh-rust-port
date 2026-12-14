#![allow(non_snake_case,non_camel_case_types,dead_code)]

pub type T_SubagentPromptRequestId = crate::brand::BrandedString<super::B_5b2d1c68e0123d839a87795215263367f02c83c049b7d3c9697236d8064d5950>;

struct D_SubagentPromptRequest {
    identity: std::rc::Rc<()>,
    f_requestId: crate::public_types::port_control_types_7e6d230e4f1a::T_SubagentPromptRequestId,
    f_childSessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId,
    f_delivery: crate::contracts::port_control_types_7e6d230e4f1a::T_SubagentDelivery,
    f_content: super::ReadonlyArray<crate::public_types::port_types_ab8501ad3776::T_PromptContentPart>,
    f_clientTimeZone: super::MaybeMissing<crate::wire::WireText>,
}
#[derive(Clone)] pub struct T_SubagentPromptRequest(std::rc::Rc<std::cell::RefCell<D_SubagentPromptRequest>>);
impl T_SubagentPromptRequest {
    pub fn new(f_requestId: crate::public_types::port_control_types_7e6d230e4f1a::T_SubagentPromptRequestId, f_childSessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId, f_delivery: crate::contracts::port_control_types_7e6d230e4f1a::T_SubagentDelivery, f_content: super::ReadonlyArray<crate::public_types::port_types_ab8501ad3776::T_PromptContentPart>, f_clientTimeZone: super::MaybeMissing<crate::wire::WireText>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_SubagentPromptRequest{identity: std::rc::Rc::new(()), f_requestId, f_childSessionId, f_delivery, f_content, f_clientTimeZone})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_requestId(&self)->crate::public_types::port_control_types_7e6d230e4f1a::T_SubagentPromptRequestId{self.0.borrow().f_requestId.clone()}
    pub fn f_childSessionId(&self)->crate::brands::port_types_22a48cfd3f08::T_SessionId{self.0.borrow().f_childSessionId.clone()}
    pub fn f_delivery(&self)->crate::contracts::port_control_types_7e6d230e4f1a::T_SubagentDelivery{self.0.borrow().f_delivery.clone()}
    pub fn f_content(&self)->super::ReadonlyArray<crate::public_types::port_types_ab8501ad3776::T_PromptContentPart>{self.0.borrow().f_content.clone()}
    pub fn f_clientTimeZone(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_clientTimeZone.clone()}
}
pub struct F_SubagentPromptRequest {
    f_requestId: crate::public_types::port_control_types_7e6d230e4f1a::T_SubagentPromptRequestId,
    f_childSessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId,
    f_delivery: crate::contracts::port_control_types_7e6d230e4f1a::T_SubagentDelivery,
    f_content: super::FrozenArray<crate::public_types::port_types_ab8501ad3776::R_U_PromptContentPart_0>,
    f_clientTimeZone: super::MaybeMissing<crate::wire::WireText>,
}
impl F_SubagentPromptRequest {
    pub fn new(f_requestId: crate::public_types::port_control_types_7e6d230e4f1a::T_SubagentPromptRequestId, f_childSessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId, f_delivery: crate::contracts::port_control_types_7e6d230e4f1a::T_SubagentDelivery, f_content: super::FrozenArray<crate::public_types::port_types_ab8501ad3776::R_U_PromptContentPart_0>, f_clientTimeZone: super::MaybeMissing<crate::wire::WireText>)->Self{Self{f_requestId, f_childSessionId, f_delivery, f_content, f_clientTimeZone}}
    pub fn f_requestId(&self)->&crate::public_types::port_control_types_7e6d230e4f1a::T_SubagentPromptRequestId{&self.f_requestId}
    pub fn f_childSessionId(&self)->&crate::brands::port_types_22a48cfd3f08::T_SessionId{&self.f_childSessionId}
    pub fn f_delivery(&self)->&crate::contracts::port_control_types_7e6d230e4f1a::T_SubagentDelivery{&self.f_delivery}
    pub fn f_content(&self)->&super::FrozenArray<crate::public_types::port_types_ab8501ad3776::R_U_PromptContentPart_0>{&self.f_content}
    pub fn f_clientTimeZone(&self)->&super::MaybeMissing<crate::wire::WireText>{&self.f_clientTimeZone}
}

