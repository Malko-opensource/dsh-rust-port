#![allow(non_snake_case,non_camel_case_types,dead_code)]

pub type T_InspectorQueryRequestId = crate::brand::BrandedString<super::B_8b3104a7c7357af5612f51ccea04b583f246951c004ecf10b87aa88b63b4bf16>;

struct D_InspectorQueryRequestFrame {
    identity: std::rc::Rc<()>,
    f_v: super::LiteralNumber<0x0000000000000000>,
    f_t: crate::public_types::S_11a284de0f4237f455acbaec748b07c1b8f7d217ba6497d5ab98b234fc0d9033,
    f_sourceId: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId,
    f_generation: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration,
    f_requestId: crate::public_types::port_frames_fbfcc3880b88::T_InspectorQueryRequestId,
    f_query: crate::public_types::port_commands_a7f34f1bc025::T_InspectorQuery,
}
#[derive(Clone)] pub struct T_InspectorQueryRequestFrame(std::rc::Rc<std::cell::RefCell<D_InspectorQueryRequestFrame>>);
impl T_InspectorQueryRequestFrame {
    pub fn new(f_v: super::LiteralNumber<0x0000000000000000>, f_t: crate::public_types::S_11a284de0f4237f455acbaec748b07c1b8f7d217ba6497d5ab98b234fc0d9033, f_sourceId: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId, f_generation: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration, f_requestId: crate::public_types::port_frames_fbfcc3880b88::T_InspectorQueryRequestId, f_query: crate::public_types::port_commands_a7f34f1bc025::T_InspectorQuery)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_InspectorQueryRequestFrame{identity: std::rc::Rc::new(()), f_v, f_t, f_sourceId, f_generation, f_requestId, f_query})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_v(&self)->super::LiteralNumber<0x0000000000000000>{self.0.borrow().f_v.clone()}
    pub fn f_t(&self)->crate::public_types::S_11a284de0f4237f455acbaec748b07c1b8f7d217ba6497d5ab98b234fc0d9033{self.0.borrow().f_t.clone()}
    pub fn f_sourceId(&self)->crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId{self.0.borrow().f_sourceId.clone()}
    pub fn f_generation(&self)->crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration{self.0.borrow().f_generation.clone()}
    pub fn f_requestId(&self)->crate::public_types::port_frames_fbfcc3880b88::T_InspectorQueryRequestId{self.0.borrow().f_requestId.clone()}
    pub fn f_query(&self)->crate::public_types::port_commands_a7f34f1bc025::T_InspectorQuery{self.0.borrow().f_query.clone()}
}
pub struct F_InspectorQueryRequestFrame {
    f_v: super::LiteralNumber<0x0000000000000000>,
    f_t: crate::public_types::S_11a284de0f4237f455acbaec748b07c1b8f7d217ba6497d5ab98b234fc0d9033,
    f_sourceId: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId,
    f_generation: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration,
    f_requestId: crate::public_types::port_frames_fbfcc3880b88::T_InspectorQueryRequestId,
    f_query: super::Snapshot<crate::public_types::port_commands_a7f34f1bc025::F_CordisTreeGetQuery>,
}
impl F_InspectorQueryRequestFrame {
    pub fn new(f_v: super::LiteralNumber<0x0000000000000000>, f_t: crate::public_types::S_11a284de0f4237f455acbaec748b07c1b8f7d217ba6497d5ab98b234fc0d9033, f_sourceId: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId, f_generation: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration, f_requestId: crate::public_types::port_frames_fbfcc3880b88::T_InspectorQueryRequestId, f_query: super::Snapshot<crate::public_types::port_commands_a7f34f1bc025::F_CordisTreeGetQuery>)->Self{Self{f_v, f_t, f_sourceId, f_generation, f_requestId, f_query}}
    pub fn f_v(&self)->&super::LiteralNumber<0x0000000000000000>{&self.f_v}
    pub fn f_t(&self)->&crate::public_types::S_11a284de0f4237f455acbaec748b07c1b8f7d217ba6497d5ab98b234fc0d9033{&self.f_t}
    pub fn f_sourceId(&self)->&crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId{&self.f_sourceId}
    pub fn f_generation(&self)->&crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration{&self.f_generation}
    pub fn f_requestId(&self)->&crate::public_types::port_frames_fbfcc3880b88::T_InspectorQueryRequestId{&self.f_requestId}
    pub fn f_query(&self)->&super::Snapshot<crate::public_types::port_commands_a7f34f1bc025::F_CordisTreeGetQuery>{&self.f_query}
}

