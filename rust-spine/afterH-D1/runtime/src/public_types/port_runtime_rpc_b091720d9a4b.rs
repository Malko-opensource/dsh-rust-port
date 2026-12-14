#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_ClientRuntimeTarget {
    identity: std::rc::Rc<()>,
    f_contextId: f64,
    f_uniqueContextId: crate::wire::WireText,
    f_source: crate::public_types::port_observation_a03fa3b7de88::T_InspectorSourceDescriptor,
    f_capability: crate::public_types::port_frames_564a31419d79::T_ClientRuntimeCapability,
}
#[derive(Clone)] pub struct T_ClientRuntimeTarget(std::rc::Rc<std::cell::RefCell<D_ClientRuntimeTarget>>);
impl T_ClientRuntimeTarget {
    pub fn new(f_contextId: f64, f_uniqueContextId: crate::wire::WireText, f_source: crate::public_types::port_observation_a03fa3b7de88::T_InspectorSourceDescriptor, f_capability: crate::public_types::port_frames_564a31419d79::T_ClientRuntimeCapability)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ClientRuntimeTarget{identity: std::rc::Rc::new(()), f_contextId, f_uniqueContextId, f_source, f_capability})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_contextId(&self)->f64{self.0.borrow().f_contextId.clone()}
    pub fn f_uniqueContextId(&self)->crate::wire::WireText{self.0.borrow().f_uniqueContextId.clone()}
    pub fn f_source(&self)->crate::public_types::port_observation_a03fa3b7de88::T_InspectorSourceDescriptor{self.0.borrow().f_source.clone()}
    pub fn f_capability(&self)->crate::public_types::port_frames_564a31419d79::T_ClientRuntimeCapability{self.0.borrow().f_capability.clone()}
}
pub struct F_ClientRuntimeTarget {
    f_contextId: f64,
    f_uniqueContextId: crate::wire::WireText,
    f_source: super::Snapshot<crate::public_types::port_observation_a03fa3b7de88::F_InspectorSourceDescriptor>,
    f_capability: super::Snapshot<crate::public_types::port_frames_564a31419d79::F_ClientRuntimeCapability>,
}
impl F_ClientRuntimeTarget {
    pub fn new(f_contextId: f64, f_uniqueContextId: crate::wire::WireText, f_source: super::Snapshot<crate::public_types::port_observation_a03fa3b7de88::F_InspectorSourceDescriptor>, f_capability: super::Snapshot<crate::public_types::port_frames_564a31419d79::F_ClientRuntimeCapability>)->Self{Self{f_contextId, f_uniqueContextId, f_source, f_capability}}
    pub fn f_contextId(&self)->&f64{&self.f_contextId}
    pub fn f_uniqueContextId(&self)->&crate::wire::WireText{&self.f_uniqueContextId}
    pub fn f_source(&self)->&super::Snapshot<crate::public_types::port_observation_a03fa3b7de88::F_InspectorSourceDescriptor>{&self.f_source}
    pub fn f_capability(&self)->&super::Snapshot<crate::public_types::port_frames_564a31419d79::F_ClientRuntimeCapability>{&self.f_capability}
}

struct B_N_ClientRuntimeTargetEvent_1 {
    identity: std::rc::Rc<()>,
    f_type: crate::public_types::S_919e95258963e45bdd768399c0f935a4b83084d42ffe6fc009770e028991397f,
    f_target: crate::public_types::port_runtime_rpc_b091720d9a4b::T_ClientRuntimeTarget,
}
#[derive(Clone)] pub struct N_ClientRuntimeTargetEvent_1(std::rc::Rc<std::cell::RefCell<B_N_ClientRuntimeTargetEvent_1>>);
impl N_ClientRuntimeTargetEvent_1 {
    pub fn new(f_type: crate::public_types::S_919e95258963e45bdd768399c0f935a4b83084d42ffe6fc009770e028991397f, f_target: crate::public_types::port_runtime_rpc_b091720d9a4b::T_ClientRuntimeTarget)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_ClientRuntimeTargetEvent_1{identity: std::rc::Rc::new(()), f_type, f_target})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_type(&self)->crate::public_types::S_919e95258963e45bdd768399c0f935a4b83084d42ffe6fc009770e028991397f{self.0.borrow().f_type.clone()}
    pub fn f_target(&self)->crate::public_types::port_runtime_rpc_b091720d9a4b::T_ClientRuntimeTarget{self.0.borrow().f_target.clone()}
}
pub struct Z_N_ClientRuntimeTargetEvent_1 {
    f_type: crate::public_types::S_919e95258963e45bdd768399c0f935a4b83084d42ffe6fc009770e028991397f,
    f_target: super::Snapshot<crate::public_types::port_runtime_rpc_b091720d9a4b::F_ClientRuntimeTarget>,
}
impl Z_N_ClientRuntimeTargetEvent_1 {
    pub fn new(f_type: crate::public_types::S_919e95258963e45bdd768399c0f935a4b83084d42ffe6fc009770e028991397f, f_target: super::Snapshot<crate::public_types::port_runtime_rpc_b091720d9a4b::F_ClientRuntimeTarget>)->Self{Self{f_type, f_target}}
    pub fn f_type(&self)->&crate::public_types::S_919e95258963e45bdd768399c0f935a4b83084d42ffe6fc009770e028991397f{&self.f_type}
    pub fn f_target(&self)->&super::Snapshot<crate::public_types::port_runtime_rpc_b091720d9a4b::F_ClientRuntimeTarget>{&self.f_target}
}

struct B_N_ClientRuntimeTargetEvent_2 {
    identity: std::rc::Rc<()>,
    f_type: crate::public_types::S_b576622fe8bfb3890fb538fe1eb9ac6050c3f6ed2407d239873f80d6acbe073d,
    f_target: crate::public_types::port_runtime_rpc_b091720d9a4b::T_ClientRuntimeTarget,
}
#[derive(Clone)] pub struct N_ClientRuntimeTargetEvent_2(std::rc::Rc<std::cell::RefCell<B_N_ClientRuntimeTargetEvent_2>>);
impl N_ClientRuntimeTargetEvent_2 {
    pub fn new(f_type: crate::public_types::S_b576622fe8bfb3890fb538fe1eb9ac6050c3f6ed2407d239873f80d6acbe073d, f_target: crate::public_types::port_runtime_rpc_b091720d9a4b::T_ClientRuntimeTarget)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_ClientRuntimeTargetEvent_2{identity: std::rc::Rc::new(()), f_type, f_target})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_type(&self)->crate::public_types::S_b576622fe8bfb3890fb538fe1eb9ac6050c3f6ed2407d239873f80d6acbe073d{self.0.borrow().f_type.clone()}
    pub fn f_target(&self)->crate::public_types::port_runtime_rpc_b091720d9a4b::T_ClientRuntimeTarget{self.0.borrow().f_target.clone()}
}
pub struct Z_N_ClientRuntimeTargetEvent_2 {
    f_type: crate::public_types::S_b576622fe8bfb3890fb538fe1eb9ac6050c3f6ed2407d239873f80d6acbe073d,
    f_target: super::Snapshot<crate::public_types::port_runtime_rpc_b091720d9a4b::F_ClientRuntimeTarget>,
}
impl Z_N_ClientRuntimeTargetEvent_2 {
    pub fn new(f_type: crate::public_types::S_b576622fe8bfb3890fb538fe1eb9ac6050c3f6ed2407d239873f80d6acbe073d, f_target: super::Snapshot<crate::public_types::port_runtime_rpc_b091720d9a4b::F_ClientRuntimeTarget>)->Self{Self{f_type, f_target}}
    pub fn f_type(&self)->&crate::public_types::S_b576622fe8bfb3890fb538fe1eb9ac6050c3f6ed2407d239873f80d6acbe073d{&self.f_type}
    pub fn f_target(&self)->&super::Snapshot<crate::public_types::port_runtime_rpc_b091720d9a4b::F_ClientRuntimeTarget>{&self.f_target}
}

#[derive(Clone)] pub enum U_ClientRuntimeTargetEvent_0 { V0(crate::public_types::port_runtime_rpc_b091720d9a4b::N_ClientRuntimeTargetEvent_1), V1(crate::public_types::port_runtime_rpc_b091720d9a4b::N_ClientRuntimeTargetEvent_2) }

pub enum R_U_ClientRuntimeTargetEvent_0 { V0(super::Snapshot<crate::public_types::port_runtime_rpc_b091720d9a4b::Z_N_ClientRuntimeTargetEvent_1>), V1(super::Snapshot<crate::public_types::port_runtime_rpc_b091720d9a4b::Z_N_ClientRuntimeTargetEvent_2>) }

pub type T_ClientRuntimeTargetEvent = crate::public_types::port_runtime_rpc_b091720d9a4b::U_ClientRuntimeTargetEvent_0;

