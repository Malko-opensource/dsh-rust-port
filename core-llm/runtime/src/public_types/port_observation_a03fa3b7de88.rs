#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_InspectorSourceDescriptor {
    identity: std::rc::Rc<()>,
    f_sourceId: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId,
    f_generation: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration,
    f_kind: crate::contracts::port_observation_a03fa3b7de88::T_InspectorSourceKind,
    f_label: crate::wire::WireText,
    f_timeOriginMs: f64,
    f_capabilities: super::ReadonlyArray<crate::public_types::port_observation_a03fa3b7de88::T_InspectorSourceCapability>,
}
#[derive(Clone)] pub struct T_InspectorSourceDescriptor(std::rc::Rc<std::cell::RefCell<D_InspectorSourceDescriptor>>);
impl T_InspectorSourceDescriptor {
    pub fn new(f_sourceId: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId, f_generation: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration, f_kind: crate::contracts::port_observation_a03fa3b7de88::T_InspectorSourceKind, f_label: crate::wire::WireText, f_timeOriginMs: f64, f_capabilities: super::ReadonlyArray<crate::public_types::port_observation_a03fa3b7de88::T_InspectorSourceCapability>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_InspectorSourceDescriptor{identity: std::rc::Rc::new(()), f_sourceId, f_generation, f_kind, f_label, f_timeOriginMs, f_capabilities})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_sourceId(&self)->crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId{self.0.borrow().f_sourceId.clone()}
    pub fn f_generation(&self)->crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration{self.0.borrow().f_generation.clone()}
    pub fn f_kind(&self)->crate::contracts::port_observation_a03fa3b7de88::T_InspectorSourceKind{self.0.borrow().f_kind.clone()}
    pub fn f_label(&self)->crate::wire::WireText{self.0.borrow().f_label.clone()}
    pub fn f_timeOriginMs(&self)->f64{self.0.borrow().f_timeOriginMs.clone()}
    pub fn f_capabilities(&self)->super::ReadonlyArray<crate::public_types::port_observation_a03fa3b7de88::T_InspectorSourceCapability>{self.0.borrow().f_capabilities.clone()}
}
pub struct F_InspectorSourceDescriptor {
    f_sourceId: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId,
    f_generation: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration,
    f_kind: crate::contracts::port_observation_a03fa3b7de88::T_InspectorSourceKind,
    f_label: crate::wire::WireText,
    f_timeOriginMs: f64,
    f_capabilities: super::FrozenArray<crate::public_types::port_observation_a03fa3b7de88::R_U_InspectorSourceCapability_0>,
}
impl F_InspectorSourceDescriptor {
    pub fn new(f_sourceId: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId, f_generation: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration, f_kind: crate::contracts::port_observation_a03fa3b7de88::T_InspectorSourceKind, f_label: crate::wire::WireText, f_timeOriginMs: f64, f_capabilities: super::FrozenArray<crate::public_types::port_observation_a03fa3b7de88::R_U_InspectorSourceCapability_0>)->Self{Self{f_sourceId, f_generation, f_kind, f_label, f_timeOriginMs, f_capabilities}}
    pub fn f_sourceId(&self)->&crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId{&self.f_sourceId}
    pub fn f_generation(&self)->&crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration{&self.f_generation}
    pub fn f_kind(&self)->&crate::contracts::port_observation_a03fa3b7de88::T_InspectorSourceKind{&self.f_kind}
    pub fn f_label(&self)->&crate::wire::WireText{&self.f_label}
    pub fn f_timeOriginMs(&self)->&f64{&self.f_timeOriginMs}
    pub fn f_capabilities(&self)->&super::FrozenArray<crate::public_types::port_observation_a03fa3b7de88::R_U_InspectorSourceCapability_0>{&self.f_capabilities}
}

#[derive(Clone)] pub enum U_InspectorSourceCapability_0 { V0(crate::public_types::port_frames_564a31419d79::T_ClientRuntimeCapability), V1(crate::public_types::port_console_frames_666382710a96::T_ClientConsoleCapability), V2(crate::public_types::port_frames_9f895eeb7b91::T_ClientSourcesCapability) }

pub enum R_U_InspectorSourceCapability_0 { V0(super::Snapshot<crate::public_types::port_frames_564a31419d79::F_ClientRuntimeCapability>), V1(super::Snapshot<crate::public_types::port_console_frames_666382710a96::F_ClientConsoleCapability>), V2(super::Snapshot<crate::public_types::port_frames_9f895eeb7b91::F_ClientSourcesCapability>) }

pub type T_InspectorSourceCapability = crate::public_types::port_observation_a03fa3b7de88::U_InspectorSourceCapability_0;

struct D_SourceOpenFrame {
    identity: std::rc::Rc<()>,
    f_v: super::LiteralNumber<0x0000000000000000>,
    f_t: crate::public_types::S_ba0f87936a8e76ad23fa9ccb17dda9c1986e4ceaaec226c122a27a46b78bd314,
    f_source: crate::public_types::port_observation_a03fa3b7de88::T_InspectorSourceDescriptor,
    f_topics: super::ReadonlyArray<crate::wire::WireText>,
}
#[derive(Clone)] pub struct T_SourceOpenFrame(std::rc::Rc<std::cell::RefCell<D_SourceOpenFrame>>);
impl T_SourceOpenFrame {
    pub fn new(f_v: super::LiteralNumber<0x0000000000000000>, f_t: crate::public_types::S_ba0f87936a8e76ad23fa9ccb17dda9c1986e4ceaaec226c122a27a46b78bd314, f_source: crate::public_types::port_observation_a03fa3b7de88::T_InspectorSourceDescriptor, f_topics: super::ReadonlyArray<crate::wire::WireText>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_SourceOpenFrame{identity: std::rc::Rc::new(()), f_v, f_t, f_source, f_topics})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_v(&self)->super::LiteralNumber<0x0000000000000000>{self.0.borrow().f_v.clone()}
    pub fn f_t(&self)->crate::public_types::S_ba0f87936a8e76ad23fa9ccb17dda9c1986e4ceaaec226c122a27a46b78bd314{self.0.borrow().f_t.clone()}
    pub fn f_source(&self)->crate::public_types::port_observation_a03fa3b7de88::T_InspectorSourceDescriptor{self.0.borrow().f_source.clone()}
    pub fn f_topics(&self)->super::ReadonlyArray<crate::wire::WireText>{self.0.borrow().f_topics.clone()}
}
pub struct F_SourceOpenFrame {
    f_v: super::LiteralNumber<0x0000000000000000>,
    f_t: crate::public_types::S_ba0f87936a8e76ad23fa9ccb17dda9c1986e4ceaaec226c122a27a46b78bd314,
    f_source: super::Snapshot<crate::public_types::port_observation_a03fa3b7de88::F_InspectorSourceDescriptor>,
    f_topics: super::FrozenArray<crate::wire::WireText>,
}
impl F_SourceOpenFrame {
    pub fn new(f_v: super::LiteralNumber<0x0000000000000000>, f_t: crate::public_types::S_ba0f87936a8e76ad23fa9ccb17dda9c1986e4ceaaec226c122a27a46b78bd314, f_source: super::Snapshot<crate::public_types::port_observation_a03fa3b7de88::F_InspectorSourceDescriptor>, f_topics: super::FrozenArray<crate::wire::WireText>)->Self{Self{f_v, f_t, f_source, f_topics}}
    pub fn f_v(&self)->&super::LiteralNumber<0x0000000000000000>{&self.f_v}
    pub fn f_t(&self)->&crate::public_types::S_ba0f87936a8e76ad23fa9ccb17dda9c1986e4ceaaec226c122a27a46b78bd314{&self.f_t}
    pub fn f_source(&self)->&super::Snapshot<crate::public_types::port_observation_a03fa3b7de88::F_InspectorSourceDescriptor>{&self.f_source}
    pub fn f_topics(&self)->&super::FrozenArray<crate::wire::WireText>{&self.f_topics}
}

struct D_SourceReplaceFrame {
    identity: std::rc::Rc<()>,
    f_v: super::LiteralNumber<0x0000000000000000>,
    f_t: crate::public_types::S_aeeb10b177c5adb49ca5b1b710246a53295ed388fbd62db07d9455e1884f5e63,
    f_sourceId: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId,
    f_generation: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration,
    f_nextSequence: f64,
    f_records: super::ReadonlyArray<crate::public_types::port_observation_a03fa3b7de88::T_InspectorRecordInput>,
}
#[derive(Clone)] pub struct T_SourceReplaceFrame(std::rc::Rc<std::cell::RefCell<D_SourceReplaceFrame>>);
impl T_SourceReplaceFrame {
    pub fn new(f_v: super::LiteralNumber<0x0000000000000000>, f_t: crate::public_types::S_aeeb10b177c5adb49ca5b1b710246a53295ed388fbd62db07d9455e1884f5e63, f_sourceId: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId, f_generation: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration, f_nextSequence: f64, f_records: super::ReadonlyArray<crate::public_types::port_observation_a03fa3b7de88::T_InspectorRecordInput>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_SourceReplaceFrame{identity: std::rc::Rc::new(()), f_v, f_t, f_sourceId, f_generation, f_nextSequence, f_records})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_v(&self)->super::LiteralNumber<0x0000000000000000>{self.0.borrow().f_v.clone()}
    pub fn f_t(&self)->crate::public_types::S_aeeb10b177c5adb49ca5b1b710246a53295ed388fbd62db07d9455e1884f5e63{self.0.borrow().f_t.clone()}
    pub fn f_sourceId(&self)->crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId{self.0.borrow().f_sourceId.clone()}
    pub fn f_generation(&self)->crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration{self.0.borrow().f_generation.clone()}
    pub fn f_nextSequence(&self)->f64{self.0.borrow().f_nextSequence.clone()}
    pub fn f_records(&self)->super::ReadonlyArray<crate::public_types::port_observation_a03fa3b7de88::T_InspectorRecordInput>{self.0.borrow().f_records.clone()}
}

struct D_InspectorRecordInput {
    identity: std::rc::Rc<()>,
    f_monotonicMs: f64,
    f_topic: crate::wire::WireText,
    f_payload: crate::public_types::port_json_09a4a81a199a::T_InspectorJsonValue,
}
#[derive(Clone)] pub struct T_InspectorRecordInput(std::rc::Rc<std::cell::RefCell<D_InspectorRecordInput>>);
impl T_InspectorRecordInput {
    pub fn new(f_monotonicMs: f64, f_topic: crate::wire::WireText, f_payload: crate::public_types::port_json_09a4a81a199a::T_InspectorJsonValue)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_InspectorRecordInput{identity: std::rc::Rc::new(()), f_monotonicMs, f_topic, f_payload})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_monotonicMs(&self)->f64{self.0.borrow().f_monotonicMs.clone()}
    pub fn f_topic(&self)->crate::wire::WireText{self.0.borrow().f_topic.clone()}
    pub fn f_payload(&self)->crate::public_types::port_json_09a4a81a199a::T_InspectorJsonValue{self.0.borrow().f_payload.clone()}
}

struct D_SourceAppendFrame {
    identity: std::rc::Rc<()>,
    f_v: super::LiteralNumber<0x0000000000000000>,
    f_t: crate::public_types::S_00290997253be5c614f54ca1d8e2a3ee06fd42d2ed026e2e2b77562d605a6c56,
    f_sourceId: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId,
    f_generation: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration,
    f_firstSequence: f64,
    f_droppedBefore: f64,
    f_records: super::ReadonlyArray<crate::public_types::port_observation_a03fa3b7de88::T_InspectorRecordInput>,
}
#[derive(Clone)] pub struct T_SourceAppendFrame(std::rc::Rc<std::cell::RefCell<D_SourceAppendFrame>>);
impl T_SourceAppendFrame {
    pub fn new(f_v: super::LiteralNumber<0x0000000000000000>, f_t: crate::public_types::S_00290997253be5c614f54ca1d8e2a3ee06fd42d2ed026e2e2b77562d605a6c56, f_sourceId: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId, f_generation: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration, f_firstSequence: f64, f_droppedBefore: f64, f_records: super::ReadonlyArray<crate::public_types::port_observation_a03fa3b7de88::T_InspectorRecordInput>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_SourceAppendFrame{identity: std::rc::Rc::new(()), f_v, f_t, f_sourceId, f_generation, f_firstSequence, f_droppedBefore, f_records})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_v(&self)->super::LiteralNumber<0x0000000000000000>{self.0.borrow().f_v.clone()}
    pub fn f_t(&self)->crate::public_types::S_00290997253be5c614f54ca1d8e2a3ee06fd42d2ed026e2e2b77562d605a6c56{self.0.borrow().f_t.clone()}
    pub fn f_sourceId(&self)->crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId{self.0.borrow().f_sourceId.clone()}
    pub fn f_generation(&self)->crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration{self.0.borrow().f_generation.clone()}
    pub fn f_firstSequence(&self)->f64{self.0.borrow().f_firstSequence.clone()}
    pub fn f_droppedBefore(&self)->f64{self.0.borrow().f_droppedBefore.clone()}
    pub fn f_records(&self)->super::ReadonlyArray<crate::public_types::port_observation_a03fa3b7de88::T_InspectorRecordInput>{self.0.borrow().f_records.clone()}
}

struct D_SourceCloseFrame {
    identity: std::rc::Rc<()>,
    f_v: super::LiteralNumber<0x0000000000000000>,
    f_t: crate::public_types::S_93b6eab89d32edb913eefdc6c22d304c31d4631938e45d4ab4ccf0a5e547061c,
    f_sourceId: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId,
    f_generation: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration,
}
#[derive(Clone)] pub struct T_SourceCloseFrame(std::rc::Rc<std::cell::RefCell<D_SourceCloseFrame>>);
impl T_SourceCloseFrame {
    pub fn new(f_v: super::LiteralNumber<0x0000000000000000>, f_t: crate::public_types::S_93b6eab89d32edb913eefdc6c22d304c31d4631938e45d4ab4ccf0a5e547061c, f_sourceId: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId, f_generation: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_SourceCloseFrame{identity: std::rc::Rc::new(()), f_v, f_t, f_sourceId, f_generation})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_v(&self)->super::LiteralNumber<0x0000000000000000>{self.0.borrow().f_v.clone()}
    pub fn f_t(&self)->crate::public_types::S_93b6eab89d32edb913eefdc6c22d304c31d4631938e45d4ab4ccf0a5e547061c{self.0.borrow().f_t.clone()}
    pub fn f_sourceId(&self)->crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId{self.0.borrow().f_sourceId.clone()}
    pub fn f_generation(&self)->crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration{self.0.borrow().f_generation.clone()}
}
pub struct F_SourceCloseFrame {
    f_v: super::LiteralNumber<0x0000000000000000>,
    f_t: crate::public_types::S_93b6eab89d32edb913eefdc6c22d304c31d4631938e45d4ab4ccf0a5e547061c,
    f_sourceId: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId,
    f_generation: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration,
}
impl F_SourceCloseFrame {
    pub fn new(f_v: super::LiteralNumber<0x0000000000000000>, f_t: crate::public_types::S_93b6eab89d32edb913eefdc6c22d304c31d4631938e45d4ab4ccf0a5e547061c, f_sourceId: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId, f_generation: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration)->Self{Self{f_v, f_t, f_sourceId, f_generation}}
    pub fn f_v(&self)->&super::LiteralNumber<0x0000000000000000>{&self.f_v}
    pub fn f_t(&self)->&crate::public_types::S_93b6eab89d32edb913eefdc6c22d304c31d4631938e45d4ab4ccf0a5e547061c{&self.f_t}
    pub fn f_sourceId(&self)->&crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId{&self.f_sourceId}
    pub fn f_generation(&self)->&crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration{&self.f_generation}
}

#[derive(Clone)] pub enum U_SourceToWorkerFrame_0 { V0(crate::public_types::port_observation_a03fa3b7de88::T_SourceOpenFrame), V1(crate::public_types::port_observation_a03fa3b7de88::T_SourceReplaceFrame), V2(crate::public_types::port_observation_a03fa3b7de88::T_SourceAppendFrame), V3(crate::public_types::port_observation_a03fa3b7de88::T_SourceCloseFrame), V4(crate::public_types::port_console_frames_666382710a96::T_ClientConsoleEventFrame), V5(crate::public_types::port_frames_564a31419d79::T_ClientRuntimeResponseFrame), V6(crate::public_types::port_frames_9f895eeb7b91::T_ClientSourceResponseFrame) }

pub type T_SourceToWorkerFrame = crate::public_types::port_observation_a03fa3b7de88::U_SourceToWorkerFrame_0;

struct D_SourceAcceptedFrame {
    identity: std::rc::Rc<()>,
    f_v: super::LiteralNumber<0x0000000000000000>,
    f_t: crate::public_types::S_14443a6ed91e90acb8b28f1c3ef08ca77d4db61ddd9a887ae1bfcde55c74cfa7,
    f_sourceId: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId,
    f_generation: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration,
}
#[derive(Clone)] pub struct T_SourceAcceptedFrame(std::rc::Rc<std::cell::RefCell<D_SourceAcceptedFrame>>);
impl T_SourceAcceptedFrame {
    pub fn new(f_v: super::LiteralNumber<0x0000000000000000>, f_t: crate::public_types::S_14443a6ed91e90acb8b28f1c3ef08ca77d4db61ddd9a887ae1bfcde55c74cfa7, f_sourceId: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId, f_generation: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_SourceAcceptedFrame{identity: std::rc::Rc::new(()), f_v, f_t, f_sourceId, f_generation})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_v(&self)->super::LiteralNumber<0x0000000000000000>{self.0.borrow().f_v.clone()}
    pub fn f_t(&self)->crate::public_types::S_14443a6ed91e90acb8b28f1c3ef08ca77d4db61ddd9a887ae1bfcde55c74cfa7{self.0.borrow().f_t.clone()}
    pub fn f_sourceId(&self)->crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId{self.0.borrow().f_sourceId.clone()}
    pub fn f_generation(&self)->crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration{self.0.borrow().f_generation.clone()}
}
pub struct F_SourceAcceptedFrame {
    f_v: super::LiteralNumber<0x0000000000000000>,
    f_t: crate::public_types::S_14443a6ed91e90acb8b28f1c3ef08ca77d4db61ddd9a887ae1bfcde55c74cfa7,
    f_sourceId: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId,
    f_generation: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration,
}
impl F_SourceAcceptedFrame {
    pub fn new(f_v: super::LiteralNumber<0x0000000000000000>, f_t: crate::public_types::S_14443a6ed91e90acb8b28f1c3ef08ca77d4db61ddd9a887ae1bfcde55c74cfa7, f_sourceId: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId, f_generation: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration)->Self{Self{f_v, f_t, f_sourceId, f_generation}}
    pub fn f_v(&self)->&super::LiteralNumber<0x0000000000000000>{&self.f_v}
    pub fn f_t(&self)->&crate::public_types::S_14443a6ed91e90acb8b28f1c3ef08ca77d4db61ddd9a887ae1bfcde55c74cfa7{&self.f_t}
    pub fn f_sourceId(&self)->&crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId{&self.f_sourceId}
    pub fn f_generation(&self)->&crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration{&self.f_generation}
}

struct D_SourceAppendAcknowledgedFrame {
    identity: std::rc::Rc<()>,
    f_v: super::LiteralNumber<0x0000000000000000>,
    f_t: crate::public_types::S_3822cdb10597068fca1042801fe7e7bd2ba99925335e38e33d05b01033190bad,
    f_sourceId: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId,
    f_generation: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration,
    f_nextSequence: f64,
}
#[derive(Clone)] pub struct T_SourceAppendAcknowledgedFrame(std::rc::Rc<std::cell::RefCell<D_SourceAppendAcknowledgedFrame>>);
impl T_SourceAppendAcknowledgedFrame {
    pub fn new(f_v: super::LiteralNumber<0x0000000000000000>, f_t: crate::public_types::S_3822cdb10597068fca1042801fe7e7bd2ba99925335e38e33d05b01033190bad, f_sourceId: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId, f_generation: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration, f_nextSequence: f64)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_SourceAppendAcknowledgedFrame{identity: std::rc::Rc::new(()), f_v, f_t, f_sourceId, f_generation, f_nextSequence})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_v(&self)->super::LiteralNumber<0x0000000000000000>{self.0.borrow().f_v.clone()}
    pub fn f_t(&self)->crate::public_types::S_3822cdb10597068fca1042801fe7e7bd2ba99925335e38e33d05b01033190bad{self.0.borrow().f_t.clone()}
    pub fn f_sourceId(&self)->crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId{self.0.borrow().f_sourceId.clone()}
    pub fn f_generation(&self)->crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration{self.0.borrow().f_generation.clone()}
    pub fn f_nextSequence(&self)->f64{self.0.borrow().f_nextSequence.clone()}
}
pub struct F_SourceAppendAcknowledgedFrame {
    f_v: super::LiteralNumber<0x0000000000000000>,
    f_t: crate::public_types::S_3822cdb10597068fca1042801fe7e7bd2ba99925335e38e33d05b01033190bad,
    f_sourceId: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId,
    f_generation: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration,
    f_nextSequence: f64,
}
impl F_SourceAppendAcknowledgedFrame {
    pub fn new(f_v: super::LiteralNumber<0x0000000000000000>, f_t: crate::public_types::S_3822cdb10597068fca1042801fe7e7bd2ba99925335e38e33d05b01033190bad, f_sourceId: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId, f_generation: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration, f_nextSequence: f64)->Self{Self{f_v, f_t, f_sourceId, f_generation, f_nextSequence}}
    pub fn f_v(&self)->&super::LiteralNumber<0x0000000000000000>{&self.f_v}
    pub fn f_t(&self)->&crate::public_types::S_3822cdb10597068fca1042801fe7e7bd2ba99925335e38e33d05b01033190bad{&self.f_t}
    pub fn f_sourceId(&self)->&crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId{&self.f_sourceId}
    pub fn f_generation(&self)->&crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration{&self.f_generation}
    pub fn f_nextSequence(&self)->&f64{&self.f_nextSequence}
}

struct D_SourceResnapshotFrame {
    identity: std::rc::Rc<()>,
    f_v: super::LiteralNumber<0x0000000000000000>,
    f_t: crate::public_types::S_775f330599600946ddecf9a0bada6b8c6a4fdce75400373e8fb250f20abb1147,
    f_sourceId: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId,
    f_generation: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration,
    f_expectedSequence: f64,
    f_reason: crate::wire::WireText,
}
#[derive(Clone)] pub struct T_SourceResnapshotFrame(std::rc::Rc<std::cell::RefCell<D_SourceResnapshotFrame>>);
impl T_SourceResnapshotFrame {
    pub fn new(f_v: super::LiteralNumber<0x0000000000000000>, f_t: crate::public_types::S_775f330599600946ddecf9a0bada6b8c6a4fdce75400373e8fb250f20abb1147, f_sourceId: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId, f_generation: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration, f_expectedSequence: f64, f_reason: crate::wire::WireText)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_SourceResnapshotFrame{identity: std::rc::Rc::new(()), f_v, f_t, f_sourceId, f_generation, f_expectedSequence, f_reason})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_v(&self)->super::LiteralNumber<0x0000000000000000>{self.0.borrow().f_v.clone()}
    pub fn f_t(&self)->crate::public_types::S_775f330599600946ddecf9a0bada6b8c6a4fdce75400373e8fb250f20abb1147{self.0.borrow().f_t.clone()}
    pub fn f_sourceId(&self)->crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId{self.0.borrow().f_sourceId.clone()}
    pub fn f_generation(&self)->crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration{self.0.borrow().f_generation.clone()}
    pub fn f_expectedSequence(&self)->f64{self.0.borrow().f_expectedSequence.clone()}
    pub fn f_reason(&self)->crate::wire::WireText{self.0.borrow().f_reason.clone()}
}
pub struct F_SourceResnapshotFrame {
    f_v: super::LiteralNumber<0x0000000000000000>,
    f_t: crate::public_types::S_775f330599600946ddecf9a0bada6b8c6a4fdce75400373e8fb250f20abb1147,
    f_sourceId: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId,
    f_generation: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration,
    f_expectedSequence: f64,
    f_reason: crate::wire::WireText,
}
impl F_SourceResnapshotFrame {
    pub fn new(f_v: super::LiteralNumber<0x0000000000000000>, f_t: crate::public_types::S_775f330599600946ddecf9a0bada6b8c6a4fdce75400373e8fb250f20abb1147, f_sourceId: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId, f_generation: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration, f_expectedSequence: f64, f_reason: crate::wire::WireText)->Self{Self{f_v, f_t, f_sourceId, f_generation, f_expectedSequence, f_reason}}
    pub fn f_v(&self)->&super::LiteralNumber<0x0000000000000000>{&self.f_v}
    pub fn f_t(&self)->&crate::public_types::S_775f330599600946ddecf9a0bada6b8c6a4fdce75400373e8fb250f20abb1147{&self.f_t}
    pub fn f_sourceId(&self)->&crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId{&self.f_sourceId}
    pub fn f_generation(&self)->&crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration{&self.f_generation}
    pub fn f_expectedSequence(&self)->&f64{&self.f_expectedSequence}
    pub fn f_reason(&self)->&crate::wire::WireText{&self.f_reason}
}

struct D_SourceRejectedFrame {
    identity: std::rc::Rc<()>,
    f_v: super::LiteralNumber<0x0000000000000000>,
    f_t: crate::public_types::S_0e7bfe86a1a0c764824d2477b95dc0becf8a87bd0f8e4b6f1043c8eebe909d2b,
    f_code: crate::public_types::S_8430038703ae92c8ccc4ad9c95096015026fc05f4a6908488275ca2d109056bc,
    f_message: crate::wire::WireText,
}
#[derive(Clone)] pub struct T_SourceRejectedFrame(std::rc::Rc<std::cell::RefCell<D_SourceRejectedFrame>>);
impl T_SourceRejectedFrame {
    pub fn new(f_v: super::LiteralNumber<0x0000000000000000>, f_t: crate::public_types::S_0e7bfe86a1a0c764824d2477b95dc0becf8a87bd0f8e4b6f1043c8eebe909d2b, f_code: crate::public_types::S_8430038703ae92c8ccc4ad9c95096015026fc05f4a6908488275ca2d109056bc, f_message: crate::wire::WireText)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_SourceRejectedFrame{identity: std::rc::Rc::new(()), f_v, f_t, f_code, f_message})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_v(&self)->super::LiteralNumber<0x0000000000000000>{self.0.borrow().f_v.clone()}
    pub fn f_t(&self)->crate::public_types::S_0e7bfe86a1a0c764824d2477b95dc0becf8a87bd0f8e4b6f1043c8eebe909d2b{self.0.borrow().f_t.clone()}
    pub fn f_code(&self)->crate::public_types::S_8430038703ae92c8ccc4ad9c95096015026fc05f4a6908488275ca2d109056bc{self.0.borrow().f_code.clone()}
    pub fn f_message(&self)->crate::wire::WireText{self.0.borrow().f_message.clone()}
}
pub struct F_SourceRejectedFrame {
    f_v: super::LiteralNumber<0x0000000000000000>,
    f_t: crate::public_types::S_0e7bfe86a1a0c764824d2477b95dc0becf8a87bd0f8e4b6f1043c8eebe909d2b,
    f_code: crate::public_types::S_8430038703ae92c8ccc4ad9c95096015026fc05f4a6908488275ca2d109056bc,
    f_message: crate::wire::WireText,
}
impl F_SourceRejectedFrame {
    pub fn new(f_v: super::LiteralNumber<0x0000000000000000>, f_t: crate::public_types::S_0e7bfe86a1a0c764824d2477b95dc0becf8a87bd0f8e4b6f1043c8eebe909d2b, f_code: crate::public_types::S_8430038703ae92c8ccc4ad9c95096015026fc05f4a6908488275ca2d109056bc, f_message: crate::wire::WireText)->Self{Self{f_v, f_t, f_code, f_message}}
    pub fn f_v(&self)->&super::LiteralNumber<0x0000000000000000>{&self.f_v}
    pub fn f_t(&self)->&crate::public_types::S_0e7bfe86a1a0c764824d2477b95dc0becf8a87bd0f8e4b6f1043c8eebe909d2b{&self.f_t}
    pub fn f_code(&self)->&crate::public_types::S_8430038703ae92c8ccc4ad9c95096015026fc05f4a6908488275ca2d109056bc{&self.f_code}
    pub fn f_message(&self)->&crate::wire::WireText{&self.f_message}
}

#[derive(Clone)] pub enum U_WorkerToSourceFrame_0 { V0(crate::public_types::port_observation_a03fa3b7de88::T_SourceAcceptedFrame), V1(crate::public_types::port_observation_a03fa3b7de88::T_SourceAppendAcknowledgedFrame), V2(crate::public_types::port_observation_a03fa3b7de88::T_SourceResnapshotFrame), V3(crate::public_types::port_observation_a03fa3b7de88::T_SourceRejectedFrame), V4(crate::public_types::port_console_frames_666382710a96::T_ClientConsoleEnableFrame), V5(crate::public_types::port_console_frames_666382710a96::T_ClientConsoleDisableFrame), V6(crate::public_types::port_frames_564a31419d79::T_ClientRuntimeCancelFrame), V7(crate::public_types::port_frames_564a31419d79::T_ClientRuntimeRequestFrame), V8(crate::public_types::port_frames_564a31419d79::T_ClientRuntimeResponseAcknowledgedFrame), V9(crate::public_types::port_frames_564a31419d79::T_ClientRuntimeSessionClosedFrame), V10(crate::public_types::port_frames_9f895eeb7b91::T_ClientSourceRequestFrame), V11(crate::public_types::port_frames_9f895eeb7b91::T_ClientSourceSessionClosedFrame) }

pub type T_WorkerToSourceFrame = crate::public_types::port_observation_a03fa3b7de88::U_WorkerToSourceFrame_0;

