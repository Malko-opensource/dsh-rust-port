#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_ClientConsoleCapability {
    identity: std::rc::Rc<()>,
    f_type: crate::public_types::S_533293e0e6ab23117765b4d96614f3f192f7340ffe02f365e24b65997f5bab32,
}
#[derive(Clone)] pub struct T_ClientConsoleCapability(std::rc::Rc<std::cell::RefCell<D_ClientConsoleCapability>>);
impl T_ClientConsoleCapability {
    pub fn new(f_type: crate::public_types::S_533293e0e6ab23117765b4d96614f3f192f7340ffe02f365e24b65997f5bab32)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ClientConsoleCapability{identity: std::rc::Rc::new(()), f_type})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_type(&self)->crate::public_types::S_533293e0e6ab23117765b4d96614f3f192f7340ffe02f365e24b65997f5bab32{self.0.borrow().f_type.clone()}
}
pub struct F_ClientConsoleCapability {
    f_type: crate::public_types::S_533293e0e6ab23117765b4d96614f3f192f7340ffe02f365e24b65997f5bab32,
}
impl F_ClientConsoleCapability {
    pub fn new(f_type: crate::public_types::S_533293e0e6ab23117765b4d96614f3f192f7340ffe02f365e24b65997f5bab32)->Self{Self{f_type}}
    pub fn f_type(&self)->&crate::public_types::S_533293e0e6ab23117765b4d96614f3f192f7340ffe02f365e24b65997f5bab32{&self.f_type}
}

struct D_ClientConsoleEventFrame {
    identity: std::rc::Rc<()>,
    f_v: super::LiteralNumber<0x0000000000000000>,
    f_t: crate::public_types::S_a8cbf8056767d3da01baff3822e998de0401f1ccd81bec3cd339c0ecacd39131,
    f_sourceId: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId,
    f_generation: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration,
    f_sessionId: crate::public_types::port_ids_ad921bc4de48::T_ClientRuntimeSessionId,
    f_event: crate::public_types::port_console_93342c619b8c::G_bc2818e0fec0c2c0d4abf26906fcd3ea77938b47370583585d98f33d34319d54,
}
#[derive(Clone)] pub struct T_ClientConsoleEventFrame(std::rc::Rc<std::cell::RefCell<D_ClientConsoleEventFrame>>);
impl T_ClientConsoleEventFrame {
    pub fn new(f_v: super::LiteralNumber<0x0000000000000000>, f_t: crate::public_types::S_a8cbf8056767d3da01baff3822e998de0401f1ccd81bec3cd339c0ecacd39131, f_sourceId: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId, f_generation: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration, f_sessionId: crate::public_types::port_ids_ad921bc4de48::T_ClientRuntimeSessionId, f_event: crate::public_types::port_console_93342c619b8c::G_bc2818e0fec0c2c0d4abf26906fcd3ea77938b47370583585d98f33d34319d54)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ClientConsoleEventFrame{identity: std::rc::Rc::new(()), f_v, f_t, f_sourceId, f_generation, f_sessionId, f_event})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_v(&self)->super::LiteralNumber<0x0000000000000000>{self.0.borrow().f_v.clone()}
    pub fn f_t(&self)->crate::public_types::S_a8cbf8056767d3da01baff3822e998de0401f1ccd81bec3cd339c0ecacd39131{self.0.borrow().f_t.clone()}
    pub fn f_sourceId(&self)->crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId{self.0.borrow().f_sourceId.clone()}
    pub fn f_generation(&self)->crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration{self.0.borrow().f_generation.clone()}
    pub fn f_sessionId(&self)->crate::public_types::port_ids_ad921bc4de48::T_ClientRuntimeSessionId{self.0.borrow().f_sessionId.clone()}
    pub fn f_event(&self)->crate::public_types::port_console_93342c619b8c::G_bc2818e0fec0c2c0d4abf26906fcd3ea77938b47370583585d98f33d34319d54{self.0.borrow().f_event.clone()}
}

struct D_ClientConsoleEnableFrame {
    identity: std::rc::Rc<()>,
    f_v: super::LiteralNumber<0x0000000000000000>,
    f_t: crate::public_types::S_d5f3a598f88198e93dab0f2fa15b010573376ae2decf05b23b937d69bc023cc3,
    f_sourceId: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId,
    f_generation: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration,
    f_sessionId: crate::public_types::port_ids_ad921bc4de48::T_ClientRuntimeSessionId,
}
#[derive(Clone)] pub struct T_ClientConsoleEnableFrame(std::rc::Rc<std::cell::RefCell<D_ClientConsoleEnableFrame>>);
impl T_ClientConsoleEnableFrame {
    pub fn new(f_v: super::LiteralNumber<0x0000000000000000>, f_t: crate::public_types::S_d5f3a598f88198e93dab0f2fa15b010573376ae2decf05b23b937d69bc023cc3, f_sourceId: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId, f_generation: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration, f_sessionId: crate::public_types::port_ids_ad921bc4de48::T_ClientRuntimeSessionId)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ClientConsoleEnableFrame{identity: std::rc::Rc::new(()), f_v, f_t, f_sourceId, f_generation, f_sessionId})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_v(&self)->super::LiteralNumber<0x0000000000000000>{self.0.borrow().f_v.clone()}
    pub fn f_t(&self)->crate::public_types::S_d5f3a598f88198e93dab0f2fa15b010573376ae2decf05b23b937d69bc023cc3{self.0.borrow().f_t.clone()}
    pub fn f_sourceId(&self)->crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId{self.0.borrow().f_sourceId.clone()}
    pub fn f_generation(&self)->crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration{self.0.borrow().f_generation.clone()}
    pub fn f_sessionId(&self)->crate::public_types::port_ids_ad921bc4de48::T_ClientRuntimeSessionId{self.0.borrow().f_sessionId.clone()}
}
pub struct F_ClientConsoleEnableFrame {
    f_v: super::LiteralNumber<0x0000000000000000>,
    f_t: crate::public_types::S_d5f3a598f88198e93dab0f2fa15b010573376ae2decf05b23b937d69bc023cc3,
    f_sourceId: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId,
    f_generation: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration,
    f_sessionId: crate::public_types::port_ids_ad921bc4de48::T_ClientRuntimeSessionId,
}
impl F_ClientConsoleEnableFrame {
    pub fn new(f_v: super::LiteralNumber<0x0000000000000000>, f_t: crate::public_types::S_d5f3a598f88198e93dab0f2fa15b010573376ae2decf05b23b937d69bc023cc3, f_sourceId: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId, f_generation: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration, f_sessionId: crate::public_types::port_ids_ad921bc4de48::T_ClientRuntimeSessionId)->Self{Self{f_v, f_t, f_sourceId, f_generation, f_sessionId}}
    pub fn f_v(&self)->&super::LiteralNumber<0x0000000000000000>{&self.f_v}
    pub fn f_t(&self)->&crate::public_types::S_d5f3a598f88198e93dab0f2fa15b010573376ae2decf05b23b937d69bc023cc3{&self.f_t}
    pub fn f_sourceId(&self)->&crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId{&self.f_sourceId}
    pub fn f_generation(&self)->&crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration{&self.f_generation}
    pub fn f_sessionId(&self)->&crate::public_types::port_ids_ad921bc4de48::T_ClientRuntimeSessionId{&self.f_sessionId}
}

struct D_ClientConsoleDisableFrame {
    identity: std::rc::Rc<()>,
    f_v: super::LiteralNumber<0x0000000000000000>,
    f_t: crate::public_types::S_5e30e9bbf06906379071e6c781b378710b5b8bfa2bc42bb4758da2a93cbd107f,
    f_sourceId: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId,
    f_generation: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration,
    f_sessionId: crate::public_types::port_ids_ad921bc4de48::T_ClientRuntimeSessionId,
}
#[derive(Clone)] pub struct T_ClientConsoleDisableFrame(std::rc::Rc<std::cell::RefCell<D_ClientConsoleDisableFrame>>);
impl T_ClientConsoleDisableFrame {
    pub fn new(f_v: super::LiteralNumber<0x0000000000000000>, f_t: crate::public_types::S_5e30e9bbf06906379071e6c781b378710b5b8bfa2bc42bb4758da2a93cbd107f, f_sourceId: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId, f_generation: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration, f_sessionId: crate::public_types::port_ids_ad921bc4de48::T_ClientRuntimeSessionId)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ClientConsoleDisableFrame{identity: std::rc::Rc::new(()), f_v, f_t, f_sourceId, f_generation, f_sessionId})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_v(&self)->super::LiteralNumber<0x0000000000000000>{self.0.borrow().f_v.clone()}
    pub fn f_t(&self)->crate::public_types::S_5e30e9bbf06906379071e6c781b378710b5b8bfa2bc42bb4758da2a93cbd107f{self.0.borrow().f_t.clone()}
    pub fn f_sourceId(&self)->crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId{self.0.borrow().f_sourceId.clone()}
    pub fn f_generation(&self)->crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration{self.0.borrow().f_generation.clone()}
    pub fn f_sessionId(&self)->crate::public_types::port_ids_ad921bc4de48::T_ClientRuntimeSessionId{self.0.borrow().f_sessionId.clone()}
}
pub struct F_ClientConsoleDisableFrame {
    f_v: super::LiteralNumber<0x0000000000000000>,
    f_t: crate::public_types::S_5e30e9bbf06906379071e6c781b378710b5b8bfa2bc42bb4758da2a93cbd107f,
    f_sourceId: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId,
    f_generation: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration,
    f_sessionId: crate::public_types::port_ids_ad921bc4de48::T_ClientRuntimeSessionId,
}
impl F_ClientConsoleDisableFrame {
    pub fn new(f_v: super::LiteralNumber<0x0000000000000000>, f_t: crate::public_types::S_5e30e9bbf06906379071e6c781b378710b5b8bfa2bc42bb4758da2a93cbd107f, f_sourceId: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId, f_generation: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration, f_sessionId: crate::public_types::port_ids_ad921bc4de48::T_ClientRuntimeSessionId)->Self{Self{f_v, f_t, f_sourceId, f_generation, f_sessionId}}
    pub fn f_v(&self)->&super::LiteralNumber<0x0000000000000000>{&self.f_v}
    pub fn f_t(&self)->&crate::public_types::S_5e30e9bbf06906379071e6c781b378710b5b8bfa2bc42bb4758da2a93cbd107f{&self.f_t}
    pub fn f_sourceId(&self)->&crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId{&self.f_sourceId}
    pub fn f_generation(&self)->&crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration{&self.f_generation}
    pub fn f_sessionId(&self)->&crate::public_types::port_ids_ad921bc4de48::T_ClientRuntimeSessionId{&self.f_sessionId}
}

