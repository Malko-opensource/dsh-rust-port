#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_ClientSourcesCapability {
    identity: std::rc::Rc<()>,
    f_type: crate::public_types::S_239accc2e94555fea1796437aff0202e33857c145755ea50aef3c5b0490b6436,
}
#[derive(Clone)] pub struct T_ClientSourcesCapability(std::rc::Rc<std::cell::RefCell<D_ClientSourcesCapability>>);
impl T_ClientSourcesCapability {
    pub fn new(f_type: crate::public_types::S_239accc2e94555fea1796437aff0202e33857c145755ea50aef3c5b0490b6436)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ClientSourcesCapability{identity: std::rc::Rc::new(()), f_type})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_type(&self)->crate::public_types::S_239accc2e94555fea1796437aff0202e33857c145755ea50aef3c5b0490b6436{self.0.borrow().f_type.clone()}
}
pub struct F_ClientSourcesCapability {
    f_type: crate::public_types::S_239accc2e94555fea1796437aff0202e33857c145755ea50aef3c5b0490b6436,
}
impl F_ClientSourcesCapability {
    pub fn new(f_type: crate::public_types::S_239accc2e94555fea1796437aff0202e33857c145755ea50aef3c5b0490b6436)->Self{Self{f_type}}
    pub fn f_type(&self)->&crate::public_types::S_239accc2e94555fea1796437aff0202e33857c145755ea50aef3c5b0490b6436{&self.f_type}
}

struct B_N_ClientSourceResponseFrame_1 {
    identity: std::rc::Rc<()>,
    f_ok: crate::wire::LiteralBool<true>,
    f_result: crate::public_types::port_commands_0a48e62c8f3e::T_ClientSourceResult,
}
#[derive(Clone)] pub struct N_ClientSourceResponseFrame_1(std::rc::Rc<std::cell::RefCell<B_N_ClientSourceResponseFrame_1>>);
impl N_ClientSourceResponseFrame_1 {
    pub fn new(f_ok: crate::wire::LiteralBool<true>, f_result: crate::public_types::port_commands_0a48e62c8f3e::T_ClientSourceResult)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_ClientSourceResponseFrame_1{identity: std::rc::Rc::new(()), f_ok, f_result})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_ok(&self)->crate::wire::LiteralBool<true>{self.0.borrow().f_ok.clone()}
    pub fn f_result(&self)->crate::public_types::port_commands_0a48e62c8f3e::T_ClientSourceResult{self.0.borrow().f_result.clone()}
}
pub struct Z_N_ClientSourceResponseFrame_1 {
    f_ok: crate::wire::LiteralBool<true>,
    f_result: crate::public_types::port_commands_0a48e62c8f3e::R_U_ClientSourceResult_0,
}
impl Z_N_ClientSourceResponseFrame_1 {
    pub fn new(f_ok: crate::wire::LiteralBool<true>, f_result: crate::public_types::port_commands_0a48e62c8f3e::R_U_ClientSourceResult_0)->Self{Self{f_ok, f_result}}
    pub fn f_ok(&self)->&crate::wire::LiteralBool<true>{&self.f_ok}
    pub fn f_result(&self)->&crate::public_types::port_commands_0a48e62c8f3e::R_U_ClientSourceResult_0{&self.f_result}
}

struct B_N_ClientSourceResponseFrame_2 {
    identity: std::rc::Rc<()>,
    f_ok: crate::wire::LiteralBool<false>,
    f_error: crate::public_types::port_commands_0a48e62c8f3e::T_ClientSourceError,
}
#[derive(Clone)] pub struct N_ClientSourceResponseFrame_2(std::rc::Rc<std::cell::RefCell<B_N_ClientSourceResponseFrame_2>>);
impl N_ClientSourceResponseFrame_2 {
    pub fn new(f_ok: crate::wire::LiteralBool<false>, f_error: crate::public_types::port_commands_0a48e62c8f3e::T_ClientSourceError)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_ClientSourceResponseFrame_2{identity: std::rc::Rc::new(()), f_ok, f_error})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_ok(&self)->crate::wire::LiteralBool<false>{self.0.borrow().f_ok.clone()}
    pub fn f_error(&self)->crate::public_types::port_commands_0a48e62c8f3e::T_ClientSourceError{self.0.borrow().f_error.clone()}
}
pub struct Z_N_ClientSourceResponseFrame_2 {
    f_ok: crate::wire::LiteralBool<false>,
    f_error: super::Snapshot<crate::public_types::port_commands_0a48e62c8f3e::F_ClientSourceError>,
}
impl Z_N_ClientSourceResponseFrame_2 {
    pub fn new(f_ok: crate::wire::LiteralBool<false>, f_error: super::Snapshot<crate::public_types::port_commands_0a48e62c8f3e::F_ClientSourceError>)->Self{Self{f_ok, f_error}}
    pub fn f_ok(&self)->&crate::wire::LiteralBool<false>{&self.f_ok}
    pub fn f_error(&self)->&super::Snapshot<crate::public_types::port_commands_0a48e62c8f3e::F_ClientSourceError>{&self.f_error}
}

#[derive(Clone)] pub enum U_ClientSourceResponseFrame_0 { V0(crate::public_types::port_frames_9f895eeb7b91::N_ClientSourceResponseFrame_1), V1(crate::public_types::port_frames_9f895eeb7b91::N_ClientSourceResponseFrame_2) }

pub enum R_U_ClientSourceResponseFrame_0 { V0(super::Snapshot<crate::public_types::port_frames_9f895eeb7b91::Z_N_ClientSourceResponseFrame_1>), V1(super::Snapshot<crate::public_types::port_frames_9f895eeb7b91::Z_N_ClientSourceResponseFrame_2>) }

struct D_ClientSourceResponseFrame {
    identity: std::rc::Rc<()>,
    f_v: super::LiteralNumber<0x0000000000000000>,
    f_t: crate::public_types::S_0c0369ae6ab2cd01b262d7628bcc1ab3370a33319c6c502a23b169ae06416e57,
    f_sourceId: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId,
    f_generation: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration,
    f_sessionId: crate::public_types::port_ids_ad921bc4de48::T_ClientSourceSessionId,
    f_requestId: crate::public_types::port_ids_ad921bc4de48::T_ClientSourceRequestId,
    f_outcome: crate::public_types::port_frames_9f895eeb7b91::U_ClientSourceResponseFrame_0,
}
#[derive(Clone)] pub struct T_ClientSourceResponseFrame(std::rc::Rc<std::cell::RefCell<D_ClientSourceResponseFrame>>);
impl T_ClientSourceResponseFrame {
    pub fn new(f_v: super::LiteralNumber<0x0000000000000000>, f_t: crate::public_types::S_0c0369ae6ab2cd01b262d7628bcc1ab3370a33319c6c502a23b169ae06416e57, f_sourceId: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId, f_generation: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration, f_sessionId: crate::public_types::port_ids_ad921bc4de48::T_ClientSourceSessionId, f_requestId: crate::public_types::port_ids_ad921bc4de48::T_ClientSourceRequestId, f_outcome: crate::public_types::port_frames_9f895eeb7b91::U_ClientSourceResponseFrame_0)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ClientSourceResponseFrame{identity: std::rc::Rc::new(()), f_v, f_t, f_sourceId, f_generation, f_sessionId, f_requestId, f_outcome})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_v(&self)->super::LiteralNumber<0x0000000000000000>{self.0.borrow().f_v.clone()}
    pub fn f_t(&self)->crate::public_types::S_0c0369ae6ab2cd01b262d7628bcc1ab3370a33319c6c502a23b169ae06416e57{self.0.borrow().f_t.clone()}
    pub fn f_sourceId(&self)->crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId{self.0.borrow().f_sourceId.clone()}
    pub fn f_generation(&self)->crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration{self.0.borrow().f_generation.clone()}
    pub fn f_sessionId(&self)->crate::public_types::port_ids_ad921bc4de48::T_ClientSourceSessionId{self.0.borrow().f_sessionId.clone()}
    pub fn f_requestId(&self)->crate::public_types::port_ids_ad921bc4de48::T_ClientSourceRequestId{self.0.borrow().f_requestId.clone()}
    pub fn f_outcome(&self)->crate::public_types::port_frames_9f895eeb7b91::U_ClientSourceResponseFrame_0{self.0.borrow().f_outcome.clone()}
}
pub struct F_ClientSourceResponseFrame {
    f_v: super::LiteralNumber<0x0000000000000000>,
    f_t: crate::public_types::S_0c0369ae6ab2cd01b262d7628bcc1ab3370a33319c6c502a23b169ae06416e57,
    f_sourceId: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId,
    f_generation: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration,
    f_sessionId: crate::public_types::port_ids_ad921bc4de48::T_ClientSourceSessionId,
    f_requestId: crate::public_types::port_ids_ad921bc4de48::T_ClientSourceRequestId,
    f_outcome: crate::public_types::port_frames_9f895eeb7b91::R_U_ClientSourceResponseFrame_0,
}
impl F_ClientSourceResponseFrame {
    pub fn new(f_v: super::LiteralNumber<0x0000000000000000>, f_t: crate::public_types::S_0c0369ae6ab2cd01b262d7628bcc1ab3370a33319c6c502a23b169ae06416e57, f_sourceId: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId, f_generation: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration, f_sessionId: crate::public_types::port_ids_ad921bc4de48::T_ClientSourceSessionId, f_requestId: crate::public_types::port_ids_ad921bc4de48::T_ClientSourceRequestId, f_outcome: crate::public_types::port_frames_9f895eeb7b91::R_U_ClientSourceResponseFrame_0)->Self{Self{f_v, f_t, f_sourceId, f_generation, f_sessionId, f_requestId, f_outcome}}
    pub fn f_v(&self)->&super::LiteralNumber<0x0000000000000000>{&self.f_v}
    pub fn f_t(&self)->&crate::public_types::S_0c0369ae6ab2cd01b262d7628bcc1ab3370a33319c6c502a23b169ae06416e57{&self.f_t}
    pub fn f_sourceId(&self)->&crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId{&self.f_sourceId}
    pub fn f_generation(&self)->&crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration{&self.f_generation}
    pub fn f_sessionId(&self)->&crate::public_types::port_ids_ad921bc4de48::T_ClientSourceSessionId{&self.f_sessionId}
    pub fn f_requestId(&self)->&crate::public_types::port_ids_ad921bc4de48::T_ClientSourceRequestId{&self.f_requestId}
    pub fn f_outcome(&self)->&crate::public_types::port_frames_9f895eeb7b91::R_U_ClientSourceResponseFrame_0{&self.f_outcome}
}

struct D_ClientSourceRequestFrame {
    identity: std::rc::Rc<()>,
    f_v: super::LiteralNumber<0x0000000000000000>,
    f_t: crate::public_types::S_b4b80f98fbe1265ca12a8cfda4febff6e94d9098a80a90f498bc578165d81f78,
    f_sourceId: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId,
    f_generation: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration,
    f_sessionId: crate::public_types::port_ids_ad921bc4de48::T_ClientSourceSessionId,
    f_requestId: crate::public_types::port_ids_ad921bc4de48::T_ClientSourceRequestId,
    f_command: crate::public_types::port_commands_0a48e62c8f3e::T_ClientSourceCommand,
}
#[derive(Clone)] pub struct T_ClientSourceRequestFrame(std::rc::Rc<std::cell::RefCell<D_ClientSourceRequestFrame>>);
impl T_ClientSourceRequestFrame {
    pub fn new(f_v: super::LiteralNumber<0x0000000000000000>, f_t: crate::public_types::S_b4b80f98fbe1265ca12a8cfda4febff6e94d9098a80a90f498bc578165d81f78, f_sourceId: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId, f_generation: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration, f_sessionId: crate::public_types::port_ids_ad921bc4de48::T_ClientSourceSessionId, f_requestId: crate::public_types::port_ids_ad921bc4de48::T_ClientSourceRequestId, f_command: crate::public_types::port_commands_0a48e62c8f3e::T_ClientSourceCommand)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ClientSourceRequestFrame{identity: std::rc::Rc::new(()), f_v, f_t, f_sourceId, f_generation, f_sessionId, f_requestId, f_command})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_v(&self)->super::LiteralNumber<0x0000000000000000>{self.0.borrow().f_v.clone()}
    pub fn f_t(&self)->crate::public_types::S_b4b80f98fbe1265ca12a8cfda4febff6e94d9098a80a90f498bc578165d81f78{self.0.borrow().f_t.clone()}
    pub fn f_sourceId(&self)->crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId{self.0.borrow().f_sourceId.clone()}
    pub fn f_generation(&self)->crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration{self.0.borrow().f_generation.clone()}
    pub fn f_sessionId(&self)->crate::public_types::port_ids_ad921bc4de48::T_ClientSourceSessionId{self.0.borrow().f_sessionId.clone()}
    pub fn f_requestId(&self)->crate::public_types::port_ids_ad921bc4de48::T_ClientSourceRequestId{self.0.borrow().f_requestId.clone()}
    pub fn f_command(&self)->crate::public_types::port_commands_0a48e62c8f3e::T_ClientSourceCommand{self.0.borrow().f_command.clone()}
}
pub struct F_ClientSourceRequestFrame {
    f_v: super::LiteralNumber<0x0000000000000000>,
    f_t: crate::public_types::S_b4b80f98fbe1265ca12a8cfda4febff6e94d9098a80a90f498bc578165d81f78,
    f_sourceId: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId,
    f_generation: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration,
    f_sessionId: crate::public_types::port_ids_ad921bc4de48::T_ClientSourceSessionId,
    f_requestId: crate::public_types::port_ids_ad921bc4de48::T_ClientSourceRequestId,
    f_command: crate::public_types::port_commands_0a48e62c8f3e::R_U_ClientSourceCommand_0,
}
impl F_ClientSourceRequestFrame {
    pub fn new(f_v: super::LiteralNumber<0x0000000000000000>, f_t: crate::public_types::S_b4b80f98fbe1265ca12a8cfda4febff6e94d9098a80a90f498bc578165d81f78, f_sourceId: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId, f_generation: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration, f_sessionId: crate::public_types::port_ids_ad921bc4de48::T_ClientSourceSessionId, f_requestId: crate::public_types::port_ids_ad921bc4de48::T_ClientSourceRequestId, f_command: crate::public_types::port_commands_0a48e62c8f3e::R_U_ClientSourceCommand_0)->Self{Self{f_v, f_t, f_sourceId, f_generation, f_sessionId, f_requestId, f_command}}
    pub fn f_v(&self)->&super::LiteralNumber<0x0000000000000000>{&self.f_v}
    pub fn f_t(&self)->&crate::public_types::S_b4b80f98fbe1265ca12a8cfda4febff6e94d9098a80a90f498bc578165d81f78{&self.f_t}
    pub fn f_sourceId(&self)->&crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId{&self.f_sourceId}
    pub fn f_generation(&self)->&crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration{&self.f_generation}
    pub fn f_sessionId(&self)->&crate::public_types::port_ids_ad921bc4de48::T_ClientSourceSessionId{&self.f_sessionId}
    pub fn f_requestId(&self)->&crate::public_types::port_ids_ad921bc4de48::T_ClientSourceRequestId{&self.f_requestId}
    pub fn f_command(&self)->&crate::public_types::port_commands_0a48e62c8f3e::R_U_ClientSourceCommand_0{&self.f_command}
}

struct D_ClientSourceSessionClosedFrame {
    identity: std::rc::Rc<()>,
    f_v: super::LiteralNumber<0x0000000000000000>,
    f_t: crate::public_types::S_15cb565d9848a40222aeb7485c54fefea80a446a24432af460b5310e03907105,
    f_sourceId: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId,
    f_generation: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration,
    f_sessionId: crate::public_types::port_ids_ad921bc4de48::T_ClientSourceSessionId,
}
#[derive(Clone)] pub struct T_ClientSourceSessionClosedFrame(std::rc::Rc<std::cell::RefCell<D_ClientSourceSessionClosedFrame>>);
impl T_ClientSourceSessionClosedFrame {
    pub fn new(f_v: super::LiteralNumber<0x0000000000000000>, f_t: crate::public_types::S_15cb565d9848a40222aeb7485c54fefea80a446a24432af460b5310e03907105, f_sourceId: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId, f_generation: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration, f_sessionId: crate::public_types::port_ids_ad921bc4de48::T_ClientSourceSessionId)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ClientSourceSessionClosedFrame{identity: std::rc::Rc::new(()), f_v, f_t, f_sourceId, f_generation, f_sessionId})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_v(&self)->super::LiteralNumber<0x0000000000000000>{self.0.borrow().f_v.clone()}
    pub fn f_t(&self)->crate::public_types::S_15cb565d9848a40222aeb7485c54fefea80a446a24432af460b5310e03907105{self.0.borrow().f_t.clone()}
    pub fn f_sourceId(&self)->crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId{self.0.borrow().f_sourceId.clone()}
    pub fn f_generation(&self)->crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration{self.0.borrow().f_generation.clone()}
    pub fn f_sessionId(&self)->crate::public_types::port_ids_ad921bc4de48::T_ClientSourceSessionId{self.0.borrow().f_sessionId.clone()}
}
pub struct F_ClientSourceSessionClosedFrame {
    f_v: super::LiteralNumber<0x0000000000000000>,
    f_t: crate::public_types::S_15cb565d9848a40222aeb7485c54fefea80a446a24432af460b5310e03907105,
    f_sourceId: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId,
    f_generation: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration,
    f_sessionId: crate::public_types::port_ids_ad921bc4de48::T_ClientSourceSessionId,
}
impl F_ClientSourceSessionClosedFrame {
    pub fn new(f_v: super::LiteralNumber<0x0000000000000000>, f_t: crate::public_types::S_15cb565d9848a40222aeb7485c54fefea80a446a24432af460b5310e03907105, f_sourceId: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId, f_generation: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration, f_sessionId: crate::public_types::port_ids_ad921bc4de48::T_ClientSourceSessionId)->Self{Self{f_v, f_t, f_sourceId, f_generation, f_sessionId}}
    pub fn f_v(&self)->&super::LiteralNumber<0x0000000000000000>{&self.f_v}
    pub fn f_t(&self)->&crate::public_types::S_15cb565d9848a40222aeb7485c54fefea80a446a24432af460b5310e03907105{&self.f_t}
    pub fn f_sourceId(&self)->&crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId{&self.f_sourceId}
    pub fn f_generation(&self)->&crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration{&self.f_generation}
    pub fn f_sessionId(&self)->&crate::public_types::port_ids_ad921bc4de48::T_ClientSourceSessionId{&self.f_sessionId}
}

