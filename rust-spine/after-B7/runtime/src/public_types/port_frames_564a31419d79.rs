#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_ClientRuntimeCapability {
    identity: std::rc::Rc<()>,
    f_type: crate::public_types::S_5acf10eb2aee4e82590e1da96fd050c130df2b089dce94b31458a86b3b8bb62f,
    f_origin: crate::wire::WireText,
}
#[derive(Clone)] pub struct T_ClientRuntimeCapability(std::rc::Rc<std::cell::RefCell<D_ClientRuntimeCapability>>);
impl T_ClientRuntimeCapability {
    pub fn new(f_type: crate::public_types::S_5acf10eb2aee4e82590e1da96fd050c130df2b089dce94b31458a86b3b8bb62f, f_origin: crate::wire::WireText)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ClientRuntimeCapability{identity: std::rc::Rc::new(()), f_type, f_origin})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_type(&self)->crate::public_types::S_5acf10eb2aee4e82590e1da96fd050c130df2b089dce94b31458a86b3b8bb62f{self.0.borrow().f_type.clone()}
    pub fn f_origin(&self)->crate::wire::WireText{self.0.borrow().f_origin.clone()}
}
pub struct F_ClientRuntimeCapability {
    f_type: crate::public_types::S_5acf10eb2aee4e82590e1da96fd050c130df2b089dce94b31458a86b3b8bb62f,
    f_origin: crate::wire::WireText,
}
impl F_ClientRuntimeCapability {
    pub fn new(f_type: crate::public_types::S_5acf10eb2aee4e82590e1da96fd050c130df2b089dce94b31458a86b3b8bb62f, f_origin: crate::wire::WireText)->Self{Self{f_type, f_origin}}
    pub fn f_type(&self)->&crate::public_types::S_5acf10eb2aee4e82590e1da96fd050c130df2b089dce94b31458a86b3b8bb62f{&self.f_type}
    pub fn f_origin(&self)->&crate::wire::WireText{&self.f_origin}
}

struct B_N_ClientRuntimeResponseFrame_1 {
    identity: std::rc::Rc<()>,
    f_ok: crate::wire::LiteralBool<true>,
    f_result: crate::public_types::port_commands_7a1c002ba341::T_ClientRuntimeResult,
}
#[derive(Clone)] pub struct N_ClientRuntimeResponseFrame_1(std::rc::Rc<std::cell::RefCell<B_N_ClientRuntimeResponseFrame_1>>);
impl N_ClientRuntimeResponseFrame_1 {
    pub fn new(f_ok: crate::wire::LiteralBool<true>, f_result: crate::public_types::port_commands_7a1c002ba341::T_ClientRuntimeResult)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_ClientRuntimeResponseFrame_1{identity: std::rc::Rc::new(()), f_ok, f_result})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_ok(&self)->crate::wire::LiteralBool<true>{self.0.borrow().f_ok.clone()}
    pub fn f_result(&self)->crate::public_types::port_commands_7a1c002ba341::T_ClientRuntimeResult{self.0.borrow().f_result.clone()}
}

struct B_N_ClientRuntimeResponseFrame_2 {
    identity: std::rc::Rc<()>,
    f_ok: crate::wire::LiteralBool<false>,
    f_error: crate::public_types::port_commands_7a1c002ba341::T_ClientRuntimeError,
}
#[derive(Clone)] pub struct N_ClientRuntimeResponseFrame_2(std::rc::Rc<std::cell::RefCell<B_N_ClientRuntimeResponseFrame_2>>);
impl N_ClientRuntimeResponseFrame_2 {
    pub fn new(f_ok: crate::wire::LiteralBool<false>, f_error: crate::public_types::port_commands_7a1c002ba341::T_ClientRuntimeError)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_ClientRuntimeResponseFrame_2{identity: std::rc::Rc::new(()), f_ok, f_error})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_ok(&self)->crate::wire::LiteralBool<false>{self.0.borrow().f_ok.clone()}
    pub fn f_error(&self)->crate::public_types::port_commands_7a1c002ba341::T_ClientRuntimeError{self.0.borrow().f_error.clone()}
}
pub struct Z_N_ClientRuntimeResponseFrame_2 {
    f_ok: crate::wire::LiteralBool<false>,
    f_error: super::Snapshot<crate::public_types::port_commands_7a1c002ba341::F_ClientRuntimeError>,
}
impl Z_N_ClientRuntimeResponseFrame_2 {
    pub fn new(f_ok: crate::wire::LiteralBool<false>, f_error: super::Snapshot<crate::public_types::port_commands_7a1c002ba341::F_ClientRuntimeError>)->Self{Self{f_ok, f_error}}
    pub fn f_ok(&self)->&crate::wire::LiteralBool<false>{&self.f_ok}
    pub fn f_error(&self)->&super::Snapshot<crate::public_types::port_commands_7a1c002ba341::F_ClientRuntimeError>{&self.f_error}
}

#[derive(Clone)] pub enum U_ClientRuntimeResponseFrame_0 { V0(crate::public_types::port_frames_564a31419d79::N_ClientRuntimeResponseFrame_1), V1(crate::public_types::port_frames_564a31419d79::N_ClientRuntimeResponseFrame_2) }

struct D_ClientRuntimeResponseFrame {
    identity: std::rc::Rc<()>,
    f_v: super::LiteralNumber<0x0000000000000000>,
    f_t: crate::public_types::S_f84c7290744aa85598bbc4bd0708841937a6eae4fd1ccd8691d907f988f12bcd,
    f_sourceId: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId,
    f_generation: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration,
    f_sessionId: crate::public_types::port_ids_ad921bc4de48::T_ClientRuntimeSessionId,
    f_requestId: crate::public_types::port_ids_ad921bc4de48::T_ClientRuntimeRequestId,
    f_outcome: crate::public_types::port_frames_564a31419d79::U_ClientRuntimeResponseFrame_0,
}
#[derive(Clone)] pub struct T_ClientRuntimeResponseFrame(std::rc::Rc<std::cell::RefCell<D_ClientRuntimeResponseFrame>>);
impl T_ClientRuntimeResponseFrame {
    pub fn new(f_v: super::LiteralNumber<0x0000000000000000>, f_t: crate::public_types::S_f84c7290744aa85598bbc4bd0708841937a6eae4fd1ccd8691d907f988f12bcd, f_sourceId: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId, f_generation: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration, f_sessionId: crate::public_types::port_ids_ad921bc4de48::T_ClientRuntimeSessionId, f_requestId: crate::public_types::port_ids_ad921bc4de48::T_ClientRuntimeRequestId, f_outcome: crate::public_types::port_frames_564a31419d79::U_ClientRuntimeResponseFrame_0)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ClientRuntimeResponseFrame{identity: std::rc::Rc::new(()), f_v, f_t, f_sourceId, f_generation, f_sessionId, f_requestId, f_outcome})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_v(&self)->super::LiteralNumber<0x0000000000000000>{self.0.borrow().f_v.clone()}
    pub fn f_t(&self)->crate::public_types::S_f84c7290744aa85598bbc4bd0708841937a6eae4fd1ccd8691d907f988f12bcd{self.0.borrow().f_t.clone()}
    pub fn f_sourceId(&self)->crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId{self.0.borrow().f_sourceId.clone()}
    pub fn f_generation(&self)->crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration{self.0.borrow().f_generation.clone()}
    pub fn f_sessionId(&self)->crate::public_types::port_ids_ad921bc4de48::T_ClientRuntimeSessionId{self.0.borrow().f_sessionId.clone()}
    pub fn f_requestId(&self)->crate::public_types::port_ids_ad921bc4de48::T_ClientRuntimeRequestId{self.0.borrow().f_requestId.clone()}
    pub fn f_outcome(&self)->crate::public_types::port_frames_564a31419d79::U_ClientRuntimeResponseFrame_0{self.0.borrow().f_outcome.clone()}
}

struct D_ClientRuntimeCancelFrame {
    identity: std::rc::Rc<()>,
    f_v: super::LiteralNumber<0x0000000000000000>,
    f_t: crate::public_types::S_3591ae8f796be8f4c6e1f7f257fd3d0486161162bbc8b1a3ad34f16d7ddfda60,
    f_sourceId: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId,
    f_generation: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration,
    f_sessionId: crate::public_types::port_ids_ad921bc4de48::T_ClientRuntimeSessionId,
    f_requestId: crate::public_types::port_ids_ad921bc4de48::T_ClientRuntimeRequestId,
}
#[derive(Clone)] pub struct T_ClientRuntimeCancelFrame(std::rc::Rc<std::cell::RefCell<D_ClientRuntimeCancelFrame>>);
impl T_ClientRuntimeCancelFrame {
    pub fn new(f_v: super::LiteralNumber<0x0000000000000000>, f_t: crate::public_types::S_3591ae8f796be8f4c6e1f7f257fd3d0486161162bbc8b1a3ad34f16d7ddfda60, f_sourceId: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId, f_generation: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration, f_sessionId: crate::public_types::port_ids_ad921bc4de48::T_ClientRuntimeSessionId, f_requestId: crate::public_types::port_ids_ad921bc4de48::T_ClientRuntimeRequestId)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ClientRuntimeCancelFrame{identity: std::rc::Rc::new(()), f_v, f_t, f_sourceId, f_generation, f_sessionId, f_requestId})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_v(&self)->super::LiteralNumber<0x0000000000000000>{self.0.borrow().f_v.clone()}
    pub fn f_t(&self)->crate::public_types::S_3591ae8f796be8f4c6e1f7f257fd3d0486161162bbc8b1a3ad34f16d7ddfda60{self.0.borrow().f_t.clone()}
    pub fn f_sourceId(&self)->crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId{self.0.borrow().f_sourceId.clone()}
    pub fn f_generation(&self)->crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration{self.0.borrow().f_generation.clone()}
    pub fn f_sessionId(&self)->crate::public_types::port_ids_ad921bc4de48::T_ClientRuntimeSessionId{self.0.borrow().f_sessionId.clone()}
    pub fn f_requestId(&self)->crate::public_types::port_ids_ad921bc4de48::T_ClientRuntimeRequestId{self.0.borrow().f_requestId.clone()}
}
pub struct F_ClientRuntimeCancelFrame {
    f_v: super::LiteralNumber<0x0000000000000000>,
    f_t: crate::public_types::S_3591ae8f796be8f4c6e1f7f257fd3d0486161162bbc8b1a3ad34f16d7ddfda60,
    f_sourceId: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId,
    f_generation: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration,
    f_sessionId: crate::public_types::port_ids_ad921bc4de48::T_ClientRuntimeSessionId,
    f_requestId: crate::public_types::port_ids_ad921bc4de48::T_ClientRuntimeRequestId,
}
impl F_ClientRuntimeCancelFrame {
    pub fn new(f_v: super::LiteralNumber<0x0000000000000000>, f_t: crate::public_types::S_3591ae8f796be8f4c6e1f7f257fd3d0486161162bbc8b1a3ad34f16d7ddfda60, f_sourceId: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId, f_generation: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration, f_sessionId: crate::public_types::port_ids_ad921bc4de48::T_ClientRuntimeSessionId, f_requestId: crate::public_types::port_ids_ad921bc4de48::T_ClientRuntimeRequestId)->Self{Self{f_v, f_t, f_sourceId, f_generation, f_sessionId, f_requestId}}
    pub fn f_v(&self)->&super::LiteralNumber<0x0000000000000000>{&self.f_v}
    pub fn f_t(&self)->&crate::public_types::S_3591ae8f796be8f4c6e1f7f257fd3d0486161162bbc8b1a3ad34f16d7ddfda60{&self.f_t}
    pub fn f_sourceId(&self)->&crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId{&self.f_sourceId}
    pub fn f_generation(&self)->&crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration{&self.f_generation}
    pub fn f_sessionId(&self)->&crate::public_types::port_ids_ad921bc4de48::T_ClientRuntimeSessionId{&self.f_sessionId}
    pub fn f_requestId(&self)->&crate::public_types::port_ids_ad921bc4de48::T_ClientRuntimeRequestId{&self.f_requestId}
}

struct D_ClientRuntimeRequestFrame {
    identity: std::rc::Rc<()>,
    f_v: super::LiteralNumber<0x0000000000000000>,
    f_t: crate::public_types::S_78b26b7caa845a31443acc2f10a0bc9873b9e5208a2eac8543a5283dbc49c3e6,
    f_sourceId: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId,
    f_generation: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration,
    f_sessionId: crate::public_types::port_ids_ad921bc4de48::T_ClientRuntimeSessionId,
    f_requestId: crate::public_types::port_ids_ad921bc4de48::T_ClientRuntimeRequestId,
    f_command: crate::public_types::port_commands_7a1c002ba341::T_ClientRuntimeCommand,
}
#[derive(Clone)] pub struct T_ClientRuntimeRequestFrame(std::rc::Rc<std::cell::RefCell<D_ClientRuntimeRequestFrame>>);
impl T_ClientRuntimeRequestFrame {
    pub fn new(f_v: super::LiteralNumber<0x0000000000000000>, f_t: crate::public_types::S_78b26b7caa845a31443acc2f10a0bc9873b9e5208a2eac8543a5283dbc49c3e6, f_sourceId: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId, f_generation: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration, f_sessionId: crate::public_types::port_ids_ad921bc4de48::T_ClientRuntimeSessionId, f_requestId: crate::public_types::port_ids_ad921bc4de48::T_ClientRuntimeRequestId, f_command: crate::public_types::port_commands_7a1c002ba341::T_ClientRuntimeCommand)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ClientRuntimeRequestFrame{identity: std::rc::Rc::new(()), f_v, f_t, f_sourceId, f_generation, f_sessionId, f_requestId, f_command})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_v(&self)->super::LiteralNumber<0x0000000000000000>{self.0.borrow().f_v.clone()}
    pub fn f_t(&self)->crate::public_types::S_78b26b7caa845a31443acc2f10a0bc9873b9e5208a2eac8543a5283dbc49c3e6{self.0.borrow().f_t.clone()}
    pub fn f_sourceId(&self)->crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId{self.0.borrow().f_sourceId.clone()}
    pub fn f_generation(&self)->crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration{self.0.borrow().f_generation.clone()}
    pub fn f_sessionId(&self)->crate::public_types::port_ids_ad921bc4de48::T_ClientRuntimeSessionId{self.0.borrow().f_sessionId.clone()}
    pub fn f_requestId(&self)->crate::public_types::port_ids_ad921bc4de48::T_ClientRuntimeRequestId{self.0.borrow().f_requestId.clone()}
    pub fn f_command(&self)->crate::public_types::port_commands_7a1c002ba341::T_ClientRuntimeCommand{self.0.borrow().f_command.clone()}
}

struct D_ClientRuntimeResponseAcknowledgedFrame {
    identity: std::rc::Rc<()>,
    f_v: super::LiteralNumber<0x0000000000000000>,
    f_t: crate::public_types::S_7127e2f36172bd9c08e3d0307dcb82f6c390a9c449c8a33c9961e55ad890817a,
    f_sourceId: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId,
    f_generation: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration,
    f_sessionId: crate::public_types::port_ids_ad921bc4de48::T_ClientRuntimeSessionId,
    f_requestId: crate::public_types::port_ids_ad921bc4de48::T_ClientRuntimeRequestId,
}
#[derive(Clone)] pub struct T_ClientRuntimeResponseAcknowledgedFrame(std::rc::Rc<std::cell::RefCell<D_ClientRuntimeResponseAcknowledgedFrame>>);
impl T_ClientRuntimeResponseAcknowledgedFrame {
    pub fn new(f_v: super::LiteralNumber<0x0000000000000000>, f_t: crate::public_types::S_7127e2f36172bd9c08e3d0307dcb82f6c390a9c449c8a33c9961e55ad890817a, f_sourceId: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId, f_generation: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration, f_sessionId: crate::public_types::port_ids_ad921bc4de48::T_ClientRuntimeSessionId, f_requestId: crate::public_types::port_ids_ad921bc4de48::T_ClientRuntimeRequestId)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ClientRuntimeResponseAcknowledgedFrame{identity: std::rc::Rc::new(()), f_v, f_t, f_sourceId, f_generation, f_sessionId, f_requestId})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_v(&self)->super::LiteralNumber<0x0000000000000000>{self.0.borrow().f_v.clone()}
    pub fn f_t(&self)->crate::public_types::S_7127e2f36172bd9c08e3d0307dcb82f6c390a9c449c8a33c9961e55ad890817a{self.0.borrow().f_t.clone()}
    pub fn f_sourceId(&self)->crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId{self.0.borrow().f_sourceId.clone()}
    pub fn f_generation(&self)->crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration{self.0.borrow().f_generation.clone()}
    pub fn f_sessionId(&self)->crate::public_types::port_ids_ad921bc4de48::T_ClientRuntimeSessionId{self.0.borrow().f_sessionId.clone()}
    pub fn f_requestId(&self)->crate::public_types::port_ids_ad921bc4de48::T_ClientRuntimeRequestId{self.0.borrow().f_requestId.clone()}
}
pub struct F_ClientRuntimeResponseAcknowledgedFrame {
    f_v: super::LiteralNumber<0x0000000000000000>,
    f_t: crate::public_types::S_7127e2f36172bd9c08e3d0307dcb82f6c390a9c449c8a33c9961e55ad890817a,
    f_sourceId: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId,
    f_generation: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration,
    f_sessionId: crate::public_types::port_ids_ad921bc4de48::T_ClientRuntimeSessionId,
    f_requestId: crate::public_types::port_ids_ad921bc4de48::T_ClientRuntimeRequestId,
}
impl F_ClientRuntimeResponseAcknowledgedFrame {
    pub fn new(f_v: super::LiteralNumber<0x0000000000000000>, f_t: crate::public_types::S_7127e2f36172bd9c08e3d0307dcb82f6c390a9c449c8a33c9961e55ad890817a, f_sourceId: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId, f_generation: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration, f_sessionId: crate::public_types::port_ids_ad921bc4de48::T_ClientRuntimeSessionId, f_requestId: crate::public_types::port_ids_ad921bc4de48::T_ClientRuntimeRequestId)->Self{Self{f_v, f_t, f_sourceId, f_generation, f_sessionId, f_requestId}}
    pub fn f_v(&self)->&super::LiteralNumber<0x0000000000000000>{&self.f_v}
    pub fn f_t(&self)->&crate::public_types::S_7127e2f36172bd9c08e3d0307dcb82f6c390a9c449c8a33c9961e55ad890817a{&self.f_t}
    pub fn f_sourceId(&self)->&crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId{&self.f_sourceId}
    pub fn f_generation(&self)->&crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration{&self.f_generation}
    pub fn f_sessionId(&self)->&crate::public_types::port_ids_ad921bc4de48::T_ClientRuntimeSessionId{&self.f_sessionId}
    pub fn f_requestId(&self)->&crate::public_types::port_ids_ad921bc4de48::T_ClientRuntimeRequestId{&self.f_requestId}
}

struct D_ClientRuntimeSessionClosedFrame {
    identity: std::rc::Rc<()>,
    f_v: super::LiteralNumber<0x0000000000000000>,
    f_t: crate::public_types::S_14326ea7da476dc64b91a376e851d9f14e7e5c1bc61841f15043cb56aa326aa6,
    f_sourceId: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId,
    f_generation: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration,
    f_sessionId: crate::public_types::port_ids_ad921bc4de48::T_ClientRuntimeSessionId,
}
#[derive(Clone)] pub struct T_ClientRuntimeSessionClosedFrame(std::rc::Rc<std::cell::RefCell<D_ClientRuntimeSessionClosedFrame>>);
impl T_ClientRuntimeSessionClosedFrame {
    pub fn new(f_v: super::LiteralNumber<0x0000000000000000>, f_t: crate::public_types::S_14326ea7da476dc64b91a376e851d9f14e7e5c1bc61841f15043cb56aa326aa6, f_sourceId: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId, f_generation: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration, f_sessionId: crate::public_types::port_ids_ad921bc4de48::T_ClientRuntimeSessionId)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ClientRuntimeSessionClosedFrame{identity: std::rc::Rc::new(()), f_v, f_t, f_sourceId, f_generation, f_sessionId})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_v(&self)->super::LiteralNumber<0x0000000000000000>{self.0.borrow().f_v.clone()}
    pub fn f_t(&self)->crate::public_types::S_14326ea7da476dc64b91a376e851d9f14e7e5c1bc61841f15043cb56aa326aa6{self.0.borrow().f_t.clone()}
    pub fn f_sourceId(&self)->crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId{self.0.borrow().f_sourceId.clone()}
    pub fn f_generation(&self)->crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration{self.0.borrow().f_generation.clone()}
    pub fn f_sessionId(&self)->crate::public_types::port_ids_ad921bc4de48::T_ClientRuntimeSessionId{self.0.borrow().f_sessionId.clone()}
}
pub struct F_ClientRuntimeSessionClosedFrame {
    f_v: super::LiteralNumber<0x0000000000000000>,
    f_t: crate::public_types::S_14326ea7da476dc64b91a376e851d9f14e7e5c1bc61841f15043cb56aa326aa6,
    f_sourceId: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId,
    f_generation: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration,
    f_sessionId: crate::public_types::port_ids_ad921bc4de48::T_ClientRuntimeSessionId,
}
impl F_ClientRuntimeSessionClosedFrame {
    pub fn new(f_v: super::LiteralNumber<0x0000000000000000>, f_t: crate::public_types::S_14326ea7da476dc64b91a376e851d9f14e7e5c1bc61841f15043cb56aa326aa6, f_sourceId: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId, f_generation: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration, f_sessionId: crate::public_types::port_ids_ad921bc4de48::T_ClientRuntimeSessionId)->Self{Self{f_v, f_t, f_sourceId, f_generation, f_sessionId}}
    pub fn f_v(&self)->&super::LiteralNumber<0x0000000000000000>{&self.f_v}
    pub fn f_t(&self)->&crate::public_types::S_14326ea7da476dc64b91a376e851d9f14e7e5c1bc61841f15043cb56aa326aa6{&self.f_t}
    pub fn f_sourceId(&self)->&crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId{&self.f_sourceId}
    pub fn f_generation(&self)->&crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration{&self.f_generation}
    pub fn f_sessionId(&self)->&crate::public_types::port_ids_ad921bc4de48::T_ClientRuntimeSessionId{&self.f_sessionId}
}

