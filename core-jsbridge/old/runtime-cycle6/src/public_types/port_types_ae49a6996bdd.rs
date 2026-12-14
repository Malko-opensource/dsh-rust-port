#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_FrameForwardingViewport {
    identity: std::rc::Rc<()>,
    f_version: f64,
    f_width: f64,
    f_height: f64,
    f_deviceScaleFactor: f64,
    f_visible: bool,
}
#[derive(Clone)] pub struct T_FrameForwardingViewport(std::rc::Rc<std::cell::RefCell<D_FrameForwardingViewport>>);
impl T_FrameForwardingViewport {
    pub fn new(f_version: f64, f_width: f64, f_height: f64, f_deviceScaleFactor: f64, f_visible: bool)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_FrameForwardingViewport{identity: std::rc::Rc::new(()), f_version, f_width, f_height, f_deviceScaleFactor, f_visible})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_version(&self)->f64{self.0.borrow().f_version.clone()}
    pub fn f_width(&self)->f64{self.0.borrow().f_width.clone()}
    pub fn f_height(&self)->f64{self.0.borrow().f_height.clone()}
    pub fn f_deviceScaleFactor(&self)->f64{self.0.borrow().f_deviceScaleFactor.clone()}
    pub fn f_visible(&self)->bool{self.0.borrow().f_visible.clone()}
}
pub struct F_FrameForwardingViewport {
    f_version: f64,
    f_width: f64,
    f_height: f64,
    f_deviceScaleFactor: f64,
    f_visible: bool,
}
impl F_FrameForwardingViewport {
    pub fn new(f_version: f64, f_width: f64, f_height: f64, f_deviceScaleFactor: f64, f_visible: bool)->Self{Self{f_version, f_width, f_height, f_deviceScaleFactor, f_visible}}
    pub fn f_version(&self)->&f64{&self.f_version}
    pub fn f_width(&self)->&f64{&self.f_width}
    pub fn f_height(&self)->&f64{&self.f_height}
    pub fn f_deviceScaleFactor(&self)->&f64{&self.f_deviceScaleFactor}
    pub fn f_visible(&self)->&bool{&self.f_visible}
}

struct D_FrameForwardingFrameMetadata {
    identity: std::rc::Rc<()>,
    f_rx: crate::brands::port_types_ae49a6996bdd::T_FrameRxId,
    f_connectionId: crate::brands::port_types_ae49a6996bdd::T_FrameConnectionId,
    f_requestId: crate::wire::WireText,
    f_frameId: f64,
    f_generation: f64,
    f_revision: f64,
    f_width: f64,
    f_height: f64,
}
#[derive(Clone)] pub struct T_FrameForwardingFrameMetadata(std::rc::Rc<std::cell::RefCell<D_FrameForwardingFrameMetadata>>);
impl T_FrameForwardingFrameMetadata {
    pub fn new(f_rx: crate::brands::port_types_ae49a6996bdd::T_FrameRxId, f_connectionId: crate::brands::port_types_ae49a6996bdd::T_FrameConnectionId, f_requestId: crate::wire::WireText, f_frameId: f64, f_generation: f64, f_revision: f64, f_width: f64, f_height: f64)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_FrameForwardingFrameMetadata{identity: std::rc::Rc::new(()), f_rx, f_connectionId, f_requestId, f_frameId, f_generation, f_revision, f_width, f_height})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_rx(&self)->crate::brands::port_types_ae49a6996bdd::T_FrameRxId{self.0.borrow().f_rx.clone()}
    pub fn f_connectionId(&self)->crate::brands::port_types_ae49a6996bdd::T_FrameConnectionId{self.0.borrow().f_connectionId.clone()}
    pub fn f_requestId(&self)->crate::wire::WireText{self.0.borrow().f_requestId.clone()}
    pub fn f_frameId(&self)->f64{self.0.borrow().f_frameId.clone()}
    pub fn f_generation(&self)->f64{self.0.borrow().f_generation.clone()}
    pub fn f_revision(&self)->f64{self.0.borrow().f_revision.clone()}
    pub fn f_width(&self)->f64{self.0.borrow().f_width.clone()}
    pub fn f_height(&self)->f64{self.0.borrow().f_height.clone()}
}
pub struct F_FrameForwardingFrameMetadata {
    f_rx: crate::brands::port_types_ae49a6996bdd::T_FrameRxId,
    f_connectionId: crate::brands::port_types_ae49a6996bdd::T_FrameConnectionId,
    f_requestId: crate::wire::WireText,
    f_frameId: f64,
    f_generation: f64,
    f_revision: f64,
    f_width: f64,
    f_height: f64,
}
impl F_FrameForwardingFrameMetadata {
    pub fn new(f_rx: crate::brands::port_types_ae49a6996bdd::T_FrameRxId, f_connectionId: crate::brands::port_types_ae49a6996bdd::T_FrameConnectionId, f_requestId: crate::wire::WireText, f_frameId: f64, f_generation: f64, f_revision: f64, f_width: f64, f_height: f64)->Self{Self{f_rx, f_connectionId, f_requestId, f_frameId, f_generation, f_revision, f_width, f_height}}
    pub fn f_rx(&self)->&crate::brands::port_types_ae49a6996bdd::T_FrameRxId{&self.f_rx}
    pub fn f_connectionId(&self)->&crate::brands::port_types_ae49a6996bdd::T_FrameConnectionId{&self.f_connectionId}
    pub fn f_requestId(&self)->&crate::wire::WireText{&self.f_requestId}
    pub fn f_frameId(&self)->&f64{&self.f_frameId}
    pub fn f_generation(&self)->&f64{&self.f_generation}
    pub fn f_revision(&self)->&f64{&self.f_revision}
    pub fn f_width(&self)->&f64{&self.f_width}
    pub fn f_height(&self)->&f64{&self.f_height}
}

struct D_FrameForwardingCapabilities {
    identity: std::rc::Rc<()>,
    f_supported: bool,
    f_reason: super::MaybeMissing<crate::wire::WireText>,
}
#[derive(Clone)] pub struct T_FrameForwardingCapabilities(std::rc::Rc<std::cell::RefCell<D_FrameForwardingCapabilities>>);
impl T_FrameForwardingCapabilities {
    pub fn new(f_supported: bool, f_reason: super::MaybeMissing<crate::wire::WireText>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_FrameForwardingCapabilities{identity: std::rc::Rc::new(()), f_supported, f_reason})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_supported(&self)->bool{self.0.borrow().f_supported.clone()}
    pub fn f_reason(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_reason.clone()}
}
pub struct F_FrameForwardingCapabilities {
    f_supported: bool,
    f_reason: super::MaybeMissing<crate::wire::WireText>,
}
impl F_FrameForwardingCapabilities {
    pub fn new(f_supported: bool, f_reason: super::MaybeMissing<crate::wire::WireText>)->Self{Self{f_supported, f_reason}}
    pub fn f_supported(&self)->&bool{&self.f_supported}
    pub fn f_reason(&self)->&super::MaybeMissing<crate::wire::WireText>{&self.f_reason}
}

struct B_N_FrameChannelState_1 {
    identity: std::rc::Rc<()>,
    f_state: crate::public_types::S_23d06567909fc29950f57befe8b0a4a9d9ca1f629b2c926957dbae4a45f68f8e,
}
#[derive(Clone)] pub struct N_FrameChannelState_1(std::rc::Rc<std::cell::RefCell<B_N_FrameChannelState_1>>);
impl N_FrameChannelState_1 {
    pub fn new(f_state: crate::public_types::S_23d06567909fc29950f57befe8b0a4a9d9ca1f629b2c926957dbae4a45f68f8e)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_FrameChannelState_1{identity: std::rc::Rc::new(()), f_state})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_state(&self)->crate::public_types::S_23d06567909fc29950f57befe8b0a4a9d9ca1f629b2c926957dbae4a45f68f8e{self.0.borrow().f_state.clone()}
}
pub struct Z_N_FrameChannelState_1 {
    f_state: crate::public_types::S_23d06567909fc29950f57befe8b0a4a9d9ca1f629b2c926957dbae4a45f68f8e,
}
impl Z_N_FrameChannelState_1 {
    pub fn new(f_state: crate::public_types::S_23d06567909fc29950f57befe8b0a4a9d9ca1f629b2c926957dbae4a45f68f8e)->Self{Self{f_state}}
    pub fn f_state(&self)->&crate::public_types::S_23d06567909fc29950f57befe8b0a4a9d9ca1f629b2c926957dbae4a45f68f8e{&self.f_state}
}

struct B_N_FrameChannelState_2 {
    identity: std::rc::Rc<()>,
    f_state: crate::public_types::S_d6e918027411c79829b57c11da84f94ee73503710f782ed88d15a3b2e34ee251,
    f_connectionId: crate::brands::port_types_ae49a6996bdd::T_FrameConnectionId,
    f_viewportVersion: super::MaybeMissing<f64>,
}
#[derive(Clone)] pub struct N_FrameChannelState_2(std::rc::Rc<std::cell::RefCell<B_N_FrameChannelState_2>>);
impl N_FrameChannelState_2 {
    pub fn new(f_state: crate::public_types::S_d6e918027411c79829b57c11da84f94ee73503710f782ed88d15a3b2e34ee251, f_connectionId: crate::brands::port_types_ae49a6996bdd::T_FrameConnectionId, f_viewportVersion: super::MaybeMissing<f64>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_FrameChannelState_2{identity: std::rc::Rc::new(()), f_state, f_connectionId, f_viewportVersion})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_state(&self)->crate::public_types::S_d6e918027411c79829b57c11da84f94ee73503710f782ed88d15a3b2e34ee251{self.0.borrow().f_state.clone()}
    pub fn f_connectionId(&self)->crate::brands::port_types_ae49a6996bdd::T_FrameConnectionId{self.0.borrow().f_connectionId.clone()}
    pub fn f_viewportVersion(&self)->super::MaybeMissing<f64>{self.0.borrow().f_viewportVersion.clone()}
}
pub struct Z_N_FrameChannelState_2 {
    f_state: crate::public_types::S_d6e918027411c79829b57c11da84f94ee73503710f782ed88d15a3b2e34ee251,
    f_connectionId: crate::brands::port_types_ae49a6996bdd::T_FrameConnectionId,
    f_viewportVersion: super::MaybeMissing<f64>,
}
impl Z_N_FrameChannelState_2 {
    pub fn new(f_state: crate::public_types::S_d6e918027411c79829b57c11da84f94ee73503710f782ed88d15a3b2e34ee251, f_connectionId: crate::brands::port_types_ae49a6996bdd::T_FrameConnectionId, f_viewportVersion: super::MaybeMissing<f64>)->Self{Self{f_state, f_connectionId, f_viewportVersion}}
    pub fn f_state(&self)->&crate::public_types::S_d6e918027411c79829b57c11da84f94ee73503710f782ed88d15a3b2e34ee251{&self.f_state}
    pub fn f_connectionId(&self)->&crate::brands::port_types_ae49a6996bdd::T_FrameConnectionId{&self.f_connectionId}
    pub fn f_viewportVersion(&self)->&super::MaybeMissing<f64>{&self.f_viewportVersion}
}

struct B_N_FrameChannelState_3 {
    identity: std::rc::Rc<()>,
    f_state: crate::public_types::S_b576622fe8bfb3890fb538fe1eb9ac6050c3f6ed2407d239873f80d6acbe073d,
    f_cause: crate::contracts::port_types_ae49a6996bdd::T_FrameChannelCloseCause,
    f_reason: crate::wire::WireText,
}
#[derive(Clone)] pub struct N_FrameChannelState_3(std::rc::Rc<std::cell::RefCell<B_N_FrameChannelState_3>>);
impl N_FrameChannelState_3 {
    pub fn new(f_state: crate::public_types::S_b576622fe8bfb3890fb538fe1eb9ac6050c3f6ed2407d239873f80d6acbe073d, f_cause: crate::contracts::port_types_ae49a6996bdd::T_FrameChannelCloseCause, f_reason: crate::wire::WireText)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_FrameChannelState_3{identity: std::rc::Rc::new(()), f_state, f_cause, f_reason})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_state(&self)->crate::public_types::S_b576622fe8bfb3890fb538fe1eb9ac6050c3f6ed2407d239873f80d6acbe073d{self.0.borrow().f_state.clone()}
    pub fn f_cause(&self)->crate::contracts::port_types_ae49a6996bdd::T_FrameChannelCloseCause{self.0.borrow().f_cause.clone()}
    pub fn f_reason(&self)->crate::wire::WireText{self.0.borrow().f_reason.clone()}
}
pub struct Z_N_FrameChannelState_3 {
    f_state: crate::public_types::S_b576622fe8bfb3890fb538fe1eb9ac6050c3f6ed2407d239873f80d6acbe073d,
    f_cause: crate::contracts::port_types_ae49a6996bdd::T_FrameChannelCloseCause,
    f_reason: crate::wire::WireText,
}
impl Z_N_FrameChannelState_3 {
    pub fn new(f_state: crate::public_types::S_b576622fe8bfb3890fb538fe1eb9ac6050c3f6ed2407d239873f80d6acbe073d, f_cause: crate::contracts::port_types_ae49a6996bdd::T_FrameChannelCloseCause, f_reason: crate::wire::WireText)->Self{Self{f_state, f_cause, f_reason}}
    pub fn f_state(&self)->&crate::public_types::S_b576622fe8bfb3890fb538fe1eb9ac6050c3f6ed2407d239873f80d6acbe073d{&self.f_state}
    pub fn f_cause(&self)->&crate::contracts::port_types_ae49a6996bdd::T_FrameChannelCloseCause{&self.f_cause}
    pub fn f_reason(&self)->&crate::wire::WireText{&self.f_reason}
}

#[derive(Clone)] pub enum U_FrameChannelState_0 { V0(crate::public_types::port_types_ae49a6996bdd::N_FrameChannelState_1), V1(crate::public_types::port_types_ae49a6996bdd::N_FrameChannelState_2), V2(crate::public_types::port_types_ae49a6996bdd::N_FrameChannelState_3) }

pub enum R_U_FrameChannelState_0 { V0(super::Snapshot<crate::public_types::port_types_ae49a6996bdd::Z_N_FrameChannelState_1>), V1(super::Snapshot<crate::public_types::port_types_ae49a6996bdd::Z_N_FrameChannelState_2>), V2(super::Snapshot<crate::public_types::port_types_ae49a6996bdd::Z_N_FrameChannelState_3>) }

pub type T_FrameChannelState = crate::public_types::port_types_ae49a6996bdd::U_FrameChannelState_0;

struct D_FrameChannelSnapshot {
    identity: std::rc::Rc<()>,
    f_rx: crate::brands::port_types_ae49a6996bdd::T_FrameRxId,
    f_sequence: f64,
    f_channel: crate::public_types::port_types_ae49a6996bdd::T_FrameChannelState,
}
#[derive(Clone)] pub struct T_FrameChannelSnapshot(std::rc::Rc<std::cell::RefCell<D_FrameChannelSnapshot>>);
impl T_FrameChannelSnapshot {
    pub fn new(f_rx: crate::brands::port_types_ae49a6996bdd::T_FrameRxId, f_sequence: f64, f_channel: crate::public_types::port_types_ae49a6996bdd::T_FrameChannelState)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_FrameChannelSnapshot{identity: std::rc::Rc::new(()), f_rx, f_sequence, f_channel})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_rx(&self)->crate::brands::port_types_ae49a6996bdd::T_FrameRxId{self.0.borrow().f_rx.clone()}
    pub fn f_sequence(&self)->f64{self.0.borrow().f_sequence.clone()}
    pub fn f_channel(&self)->crate::public_types::port_types_ae49a6996bdd::T_FrameChannelState{self.0.borrow().f_channel.clone()}
}
pub struct F_FrameChannelSnapshot {
    f_rx: crate::brands::port_types_ae49a6996bdd::T_FrameRxId,
    f_sequence: f64,
    f_channel: crate::public_types::port_types_ae49a6996bdd::R_U_FrameChannelState_0,
}
impl F_FrameChannelSnapshot {
    pub fn new(f_rx: crate::brands::port_types_ae49a6996bdd::T_FrameRxId, f_sequence: f64, f_channel: crate::public_types::port_types_ae49a6996bdd::R_U_FrameChannelState_0)->Self{Self{f_rx, f_sequence, f_channel}}
    pub fn f_rx(&self)->&crate::brands::port_types_ae49a6996bdd::T_FrameRxId{&self.f_rx}
    pub fn f_sequence(&self)->&f64{&self.f_sequence}
    pub fn f_channel(&self)->&crate::public_types::port_types_ae49a6996bdd::R_U_FrameChannelState_0{&self.f_channel}
}

struct B_N_FrameForwardingEvent_1 {
    identity: std::rc::Rc<()>,
    f_kind: crate::public_types::S_adea598f730dfa782b9e38dccf785915c80b720ac0357519a1b02efeb466b663,
    f_channels: super::ReadonlyArray<crate::public_types::port_types_ae49a6996bdd::T_FrameChannelSnapshot>,
}
#[derive(Clone)] pub struct N_FrameForwardingEvent_1(std::rc::Rc<std::cell::RefCell<B_N_FrameForwardingEvent_1>>);
impl N_FrameForwardingEvent_1 {
    pub fn new(f_kind: crate::public_types::S_adea598f730dfa782b9e38dccf785915c80b720ac0357519a1b02efeb466b663, f_channels: super::ReadonlyArray<crate::public_types::port_types_ae49a6996bdd::T_FrameChannelSnapshot>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_FrameForwardingEvent_1{identity: std::rc::Rc::new(()), f_kind, f_channels})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_kind(&self)->crate::public_types::S_adea598f730dfa782b9e38dccf785915c80b720ac0357519a1b02efeb466b663{self.0.borrow().f_kind.clone()}
    pub fn f_channels(&self)->super::ReadonlyArray<crate::public_types::port_types_ae49a6996bdd::T_FrameChannelSnapshot>{self.0.borrow().f_channels.clone()}
}
pub struct Z_N_FrameForwardingEvent_1 {
    f_kind: crate::public_types::S_adea598f730dfa782b9e38dccf785915c80b720ac0357519a1b02efeb466b663,
    f_channels: super::FrozenArray<super::Snapshot<crate::public_types::port_types_ae49a6996bdd::F_FrameChannelSnapshot>>,
}
impl Z_N_FrameForwardingEvent_1 {
    pub fn new(f_kind: crate::public_types::S_adea598f730dfa782b9e38dccf785915c80b720ac0357519a1b02efeb466b663, f_channels: super::FrozenArray<super::Snapshot<crate::public_types::port_types_ae49a6996bdd::F_FrameChannelSnapshot>>)->Self{Self{f_kind, f_channels}}
    pub fn f_kind(&self)->&crate::public_types::S_adea598f730dfa782b9e38dccf785915c80b720ac0357519a1b02efeb466b663{&self.f_kind}
    pub fn f_channels(&self)->&super::FrozenArray<super::Snapshot<crate::public_types::port_types_ae49a6996bdd::F_FrameChannelSnapshot>>{&self.f_channels}
}

struct B_N_FrameForwardingEvent_2 {
    base: crate::public_types::port_types_ae49a6996bdd::T_FrameChannelSnapshot,
    f_kind: crate::public_types::S_32fe42bfaceb7a1c8788a162e1cbbb70f21109c386756338b84252cbd7d520bb,
}
#[derive(Clone)] pub struct N_FrameForwardingEvent_2(std::rc::Rc<std::cell::RefCell<B_N_FrameForwardingEvent_2>>);
impl N_FrameForwardingEvent_2 {
    pub fn new(f_rx: crate::brands::port_types_ae49a6996bdd::T_FrameRxId, f_sequence: f64, f_channel: crate::public_types::port_types_ae49a6996bdd::T_FrameChannelState, f_kind: crate::public_types::S_32fe42bfaceb7a1c8788a162e1cbbb70f21109c386756338b84252cbd7d520bb)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_FrameForwardingEvent_2{base: <crate::public_types::port_types_ae49a6996bdd::T_FrameChannelSnapshot>::new(f_rx, f_sequence, f_channel), f_kind})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}
    pub fn as_base(&self)->crate::public_types::port_types_ae49a6996bdd::T_FrameChannelSnapshot { self.0.borrow().base.clone() }
    pub fn object_identity(&self)->std::rc::Rc<()> { self.as_base().object_identity() }
    pub fn f_rx(&self)->crate::brands::port_types_ae49a6996bdd::T_FrameRxId{self.as_base().f_rx()}
    pub fn f_sequence(&self)->f64{self.as_base().f_sequence()}
    pub fn f_channel(&self)->crate::public_types::port_types_ae49a6996bdd::T_FrameChannelState{self.as_base().f_channel()}
    pub fn f_kind(&self)->crate::public_types::S_32fe42bfaceb7a1c8788a162e1cbbb70f21109c386756338b84252cbd7d520bb{self.0.borrow().f_kind.clone()}
}
pub struct Z_N_FrameForwardingEvent_2 {
    f_rx: crate::brands::port_types_ae49a6996bdd::T_FrameRxId,
    f_sequence: f64,
    f_channel: crate::public_types::port_types_ae49a6996bdd::R_U_FrameChannelState_0,
    f_kind: crate::public_types::S_32fe42bfaceb7a1c8788a162e1cbbb70f21109c386756338b84252cbd7d520bb,
}
impl Z_N_FrameForwardingEvent_2 {
    pub fn new(f_rx: crate::brands::port_types_ae49a6996bdd::T_FrameRxId, f_sequence: f64, f_channel: crate::public_types::port_types_ae49a6996bdd::R_U_FrameChannelState_0, f_kind: crate::public_types::S_32fe42bfaceb7a1c8788a162e1cbbb70f21109c386756338b84252cbd7d520bb)->Self{Self{f_rx, f_sequence, f_channel, f_kind}}
    pub fn f_rx(&self)->&crate::brands::port_types_ae49a6996bdd::T_FrameRxId{&self.f_rx}
    pub fn f_sequence(&self)->&f64{&self.f_sequence}
    pub fn f_channel(&self)->&crate::public_types::port_types_ae49a6996bdd::R_U_FrameChannelState_0{&self.f_channel}
    pub fn f_kind(&self)->&crate::public_types::S_32fe42bfaceb7a1c8788a162e1cbbb70f21109c386756338b84252cbd7d520bb{&self.f_kind}
}

struct B_N_FrameForwardingEvent_3 {
    identity: std::rc::Rc<()>,
    f_kind: crate::public_types::S_956cf800b881b7a8aac39ddda96b0c454aa4bae77e1053ec99c1837debd9e693,
    f_rx: crate::brands::port_types_ae49a6996bdd::T_FrameRxId,
    f_connectionId: crate::brands::port_types_ae49a6996bdd::T_FrameConnectionId,
    f_source: crate::contracts::port_types_ae49a6996bdd::T_FrameFailureSource,
    f_requestId: super::MaybeMissing<crate::wire::WireText>,
    f_error: crate::wire::WireText,
}
#[derive(Clone)] pub struct N_FrameForwardingEvent_3(std::rc::Rc<std::cell::RefCell<B_N_FrameForwardingEvent_3>>);
impl N_FrameForwardingEvent_3 {
    pub fn new(f_kind: crate::public_types::S_956cf800b881b7a8aac39ddda96b0c454aa4bae77e1053ec99c1837debd9e693, f_rx: crate::brands::port_types_ae49a6996bdd::T_FrameRxId, f_connectionId: crate::brands::port_types_ae49a6996bdd::T_FrameConnectionId, f_source: crate::contracts::port_types_ae49a6996bdd::T_FrameFailureSource, f_requestId: super::MaybeMissing<crate::wire::WireText>, f_error: crate::wire::WireText)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_FrameForwardingEvent_3{identity: std::rc::Rc::new(()), f_kind, f_rx, f_connectionId, f_source, f_requestId, f_error})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_kind(&self)->crate::public_types::S_956cf800b881b7a8aac39ddda96b0c454aa4bae77e1053ec99c1837debd9e693{self.0.borrow().f_kind.clone()}
    pub fn f_rx(&self)->crate::brands::port_types_ae49a6996bdd::T_FrameRxId{self.0.borrow().f_rx.clone()}
    pub fn f_connectionId(&self)->crate::brands::port_types_ae49a6996bdd::T_FrameConnectionId{self.0.borrow().f_connectionId.clone()}
    pub fn f_source(&self)->crate::contracts::port_types_ae49a6996bdd::T_FrameFailureSource{self.0.borrow().f_source.clone()}
    pub fn f_requestId(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_requestId.clone()}
    pub fn f_error(&self)->crate::wire::WireText{self.0.borrow().f_error.clone()}
}
pub struct Z_N_FrameForwardingEvent_3 {
    f_kind: crate::public_types::S_956cf800b881b7a8aac39ddda96b0c454aa4bae77e1053ec99c1837debd9e693,
    f_rx: crate::brands::port_types_ae49a6996bdd::T_FrameRxId,
    f_connectionId: crate::brands::port_types_ae49a6996bdd::T_FrameConnectionId,
    f_source: crate::contracts::port_types_ae49a6996bdd::T_FrameFailureSource,
    f_requestId: super::MaybeMissing<crate::wire::WireText>,
    f_error: crate::wire::WireText,
}
impl Z_N_FrameForwardingEvent_3 {
    pub fn new(f_kind: crate::public_types::S_956cf800b881b7a8aac39ddda96b0c454aa4bae77e1053ec99c1837debd9e693, f_rx: crate::brands::port_types_ae49a6996bdd::T_FrameRxId, f_connectionId: crate::brands::port_types_ae49a6996bdd::T_FrameConnectionId, f_source: crate::contracts::port_types_ae49a6996bdd::T_FrameFailureSource, f_requestId: super::MaybeMissing<crate::wire::WireText>, f_error: crate::wire::WireText)->Self{Self{f_kind, f_rx, f_connectionId, f_source, f_requestId, f_error}}
    pub fn f_kind(&self)->&crate::public_types::S_956cf800b881b7a8aac39ddda96b0c454aa4bae77e1053ec99c1837debd9e693{&self.f_kind}
    pub fn f_rx(&self)->&crate::brands::port_types_ae49a6996bdd::T_FrameRxId{&self.f_rx}
    pub fn f_connectionId(&self)->&crate::brands::port_types_ae49a6996bdd::T_FrameConnectionId{&self.f_connectionId}
    pub fn f_source(&self)->&crate::contracts::port_types_ae49a6996bdd::T_FrameFailureSource{&self.f_source}
    pub fn f_requestId(&self)->&super::MaybeMissing<crate::wire::WireText>{&self.f_requestId}
    pub fn f_error(&self)->&crate::wire::WireText{&self.f_error}
}

#[derive(Clone)] pub enum U_FrameForwardingEvent_0 { V0(crate::public_types::port_types_ae49a6996bdd::N_FrameForwardingEvent_1), V1(crate::public_types::port_types_ae49a6996bdd::N_FrameForwardingEvent_2), V2(crate::public_types::port_types_ae49a6996bdd::N_FrameForwardingEvent_3) }

pub enum R_U_FrameForwardingEvent_0 { V0(super::Snapshot<crate::public_types::port_types_ae49a6996bdd::Z_N_FrameForwardingEvent_1>), V1(super::Snapshot<crate::public_types::port_types_ae49a6996bdd::Z_N_FrameForwardingEvent_2>), V2(super::Snapshot<crate::public_types::port_types_ae49a6996bdd::Z_N_FrameForwardingEvent_3>) }

pub type T_FrameForwardingEvent = crate::public_types::port_types_ae49a6996bdd::U_FrameForwardingEvent_0;

struct B_N_FrameViewportResult_1 {
    identity: std::rc::Rc<()>,
    f_applied: crate::wire::LiteralBool<true>,
    f_connectionId: crate::brands::port_types_ae49a6996bdd::T_FrameConnectionId,
}
#[derive(Clone)] pub struct N_FrameViewportResult_1(std::rc::Rc<std::cell::RefCell<B_N_FrameViewportResult_1>>);
impl N_FrameViewportResult_1 {
    pub fn new(f_applied: crate::wire::LiteralBool<true>, f_connectionId: crate::brands::port_types_ae49a6996bdd::T_FrameConnectionId)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_FrameViewportResult_1{identity: std::rc::Rc::new(()), f_applied, f_connectionId})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_applied(&self)->crate::wire::LiteralBool<true>{self.0.borrow().f_applied.clone()}
    pub fn f_connectionId(&self)->crate::brands::port_types_ae49a6996bdd::T_FrameConnectionId{self.0.borrow().f_connectionId.clone()}
}
pub struct Z_N_FrameViewportResult_1 {
    f_applied: crate::wire::LiteralBool<true>,
    f_connectionId: crate::brands::port_types_ae49a6996bdd::T_FrameConnectionId,
}
impl Z_N_FrameViewportResult_1 {
    pub fn new(f_applied: crate::wire::LiteralBool<true>, f_connectionId: crate::brands::port_types_ae49a6996bdd::T_FrameConnectionId)->Self{Self{f_applied, f_connectionId}}
    pub fn f_applied(&self)->&crate::wire::LiteralBool<true>{&self.f_applied}
    pub fn f_connectionId(&self)->&crate::brands::port_types_ae49a6996bdd::T_FrameConnectionId{&self.f_connectionId}
}

struct B_N_FrameViewportResult_2 {
    identity: std::rc::Rc<()>,
    f_applied: crate::wire::LiteralBool<false>,
    f_reason: crate::public_types::S_a0b158da370aecc7149c3a636238a43261433399ef3115001086c09ce92bf7f3,
}
#[derive(Clone)] pub struct N_FrameViewportResult_2(std::rc::Rc<std::cell::RefCell<B_N_FrameViewportResult_2>>);
impl N_FrameViewportResult_2 {
    pub fn new(f_applied: crate::wire::LiteralBool<false>, f_reason: crate::public_types::S_a0b158da370aecc7149c3a636238a43261433399ef3115001086c09ce92bf7f3)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_FrameViewportResult_2{identity: std::rc::Rc::new(()), f_applied, f_reason})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_applied(&self)->crate::wire::LiteralBool<false>{self.0.borrow().f_applied.clone()}
    pub fn f_reason(&self)->crate::public_types::S_a0b158da370aecc7149c3a636238a43261433399ef3115001086c09ce92bf7f3{self.0.borrow().f_reason.clone()}
}
pub struct Z_N_FrameViewportResult_2 {
    f_applied: crate::wire::LiteralBool<false>,
    f_reason: crate::public_types::S_a0b158da370aecc7149c3a636238a43261433399ef3115001086c09ce92bf7f3,
}
impl Z_N_FrameViewportResult_2 {
    pub fn new(f_applied: crate::wire::LiteralBool<false>, f_reason: crate::public_types::S_a0b158da370aecc7149c3a636238a43261433399ef3115001086c09ce92bf7f3)->Self{Self{f_applied, f_reason}}
    pub fn f_applied(&self)->&crate::wire::LiteralBool<false>{&self.f_applied}
    pub fn f_reason(&self)->&crate::public_types::S_a0b158da370aecc7149c3a636238a43261433399ef3115001086c09ce92bf7f3{&self.f_reason}
}

struct B_N_FrameViewportResult_3 {
    identity: std::rc::Rc<()>,
    f_applied: crate::wire::LiteralBool<false>,
    f_reason: crate::public_types::S_80aac7f54504a63d051aed122e7e7b1ac2c4c864990f072ccac04952b9ffef27,
    f_currentVersion: f64,
}
#[derive(Clone)] pub struct N_FrameViewportResult_3(std::rc::Rc<std::cell::RefCell<B_N_FrameViewportResult_3>>);
impl N_FrameViewportResult_3 {
    pub fn new(f_applied: crate::wire::LiteralBool<false>, f_reason: crate::public_types::S_80aac7f54504a63d051aed122e7e7b1ac2c4c864990f072ccac04952b9ffef27, f_currentVersion: f64)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_FrameViewportResult_3{identity: std::rc::Rc::new(()), f_applied, f_reason, f_currentVersion})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_applied(&self)->crate::wire::LiteralBool<false>{self.0.borrow().f_applied.clone()}
    pub fn f_reason(&self)->crate::public_types::S_80aac7f54504a63d051aed122e7e7b1ac2c4c864990f072ccac04952b9ffef27{self.0.borrow().f_reason.clone()}
    pub fn f_currentVersion(&self)->f64{self.0.borrow().f_currentVersion.clone()}
}
pub struct Z_N_FrameViewportResult_3 {
    f_applied: crate::wire::LiteralBool<false>,
    f_reason: crate::public_types::S_80aac7f54504a63d051aed122e7e7b1ac2c4c864990f072ccac04952b9ffef27,
    f_currentVersion: f64,
}
impl Z_N_FrameViewportResult_3 {
    pub fn new(f_applied: crate::wire::LiteralBool<false>, f_reason: crate::public_types::S_80aac7f54504a63d051aed122e7e7b1ac2c4c864990f072ccac04952b9ffef27, f_currentVersion: f64)->Self{Self{f_applied, f_reason, f_currentVersion}}
    pub fn f_applied(&self)->&crate::wire::LiteralBool<false>{&self.f_applied}
    pub fn f_reason(&self)->&crate::public_types::S_80aac7f54504a63d051aed122e7e7b1ac2c4c864990f072ccac04952b9ffef27{&self.f_reason}
    pub fn f_currentVersion(&self)->&f64{&self.f_currentVersion}
}

#[derive(Clone)] pub enum U_FrameViewportResult_0 { V0(crate::public_types::port_types_ae49a6996bdd::N_FrameViewportResult_1), V1(crate::public_types::port_types_ae49a6996bdd::N_FrameViewportResult_2), V2(crate::public_types::port_types_ae49a6996bdd::N_FrameViewportResult_3) }

pub enum R_U_FrameViewportResult_0 { V0(super::Snapshot<crate::public_types::port_types_ae49a6996bdd::Z_N_FrameViewportResult_1>), V1(super::Snapshot<crate::public_types::port_types_ae49a6996bdd::Z_N_FrameViewportResult_2>), V2(super::Snapshot<crate::public_types::port_types_ae49a6996bdd::Z_N_FrameViewportResult_3>) }

pub type T_FrameViewportResult = crate::public_types::port_types_ae49a6996bdd::U_FrameViewportResult_0;

pub use crate::brands::port_types_ae49a6996bdd::T_FrameRxId as T_FrameRxId;

pub use crate::brands::port_types_ae49a6996bdd::T_FrameConnectionId as T_FrameConnectionId;

pub use crate::contracts::port_types_ae49a6996bdd::T_FrameChannelCloseCause as T_FrameChannelCloseCause;

pub use crate::contracts::port_types_ae49a6996bdd::T_FrameFailureSource as T_FrameFailureSource;

