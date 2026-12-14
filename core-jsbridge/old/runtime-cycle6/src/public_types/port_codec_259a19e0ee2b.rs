#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_InspectorQueryFrameIdentity {
    identity: std::rc::Rc<()>,
    f_sourceId: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId,
    f_generation: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration,
    f_requestId: crate::public_types::port_frames_fbfcc3880b88::T_InspectorQueryRequestId,
}
#[derive(Clone)] pub struct T_InspectorQueryFrameIdentity(std::rc::Rc<std::cell::RefCell<D_InspectorQueryFrameIdentity>>);
impl T_InspectorQueryFrameIdentity {
    pub fn new(f_sourceId: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId, f_generation: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration, f_requestId: crate::public_types::port_frames_fbfcc3880b88::T_InspectorQueryRequestId)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_InspectorQueryFrameIdentity{identity: std::rc::Rc::new(()), f_sourceId, f_generation, f_requestId})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_sourceId(&self)->crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId{self.0.borrow().f_sourceId.clone()}
    pub fn f_generation(&self)->crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration{self.0.borrow().f_generation.clone()}
    pub fn f_requestId(&self)->crate::public_types::port_frames_fbfcc3880b88::T_InspectorQueryRequestId{self.0.borrow().f_requestId.clone()}
}
pub struct F_InspectorQueryFrameIdentity {
    f_sourceId: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId,
    f_generation: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration,
    f_requestId: crate::public_types::port_frames_fbfcc3880b88::T_InspectorQueryRequestId,
}
impl F_InspectorQueryFrameIdentity {
    pub fn new(f_sourceId: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId, f_generation: crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration, f_requestId: crate::public_types::port_frames_fbfcc3880b88::T_InspectorQueryRequestId)->Self{Self{f_sourceId, f_generation, f_requestId}}
    pub fn f_sourceId(&self)->&crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceId{&self.f_sourceId}
    pub fn f_generation(&self)->&crate::public_types::port_ids_ad921bc4de48::T_InspectorSourceGeneration{&self.f_generation}
    pub fn f_requestId(&self)->&crate::public_types::port_frames_fbfcc3880b88::T_InspectorQueryRequestId{&self.f_requestId}
}

