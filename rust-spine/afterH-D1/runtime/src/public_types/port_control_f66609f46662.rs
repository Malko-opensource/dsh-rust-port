#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_InspectorWorkerConfig {
    identity: std::rc::Rc<()>,
    f_host: crate::public_types::S_b309a0134773b80571c2f1bc7e563fdcbd3786fa27e00f66ee7aff1ccd6a8a9e,
    f_startPort: f64,
    f_targetId: crate::wire::WireText,
    f_clientToken: crate::wire::WireText,
    f_clientOrigins: super::ReadonlyArray<crate::wire::WireText>,
    f_maxSourceFrameBytes: f64,
    f_maxSourceRecordsPerFrame: f64,
    f_maxRetainedRequests: f64,
    f_maxJournalBytes: f64,
    f_clientRuntimeTimeoutMs: f64,
    f_maxClientSourceBytes: f64,
    f_maxCordisNodes: f64,
    f_maxDisconnectedCordisTrees: f64,
}
#[derive(Clone)] pub struct T_InspectorWorkerConfig(std::rc::Rc<std::cell::RefCell<D_InspectorWorkerConfig>>);
impl T_InspectorWorkerConfig {
    pub fn new(f_host: crate::public_types::S_b309a0134773b80571c2f1bc7e563fdcbd3786fa27e00f66ee7aff1ccd6a8a9e, f_startPort: f64, f_targetId: crate::wire::WireText, f_clientToken: crate::wire::WireText, f_clientOrigins: super::ReadonlyArray<crate::wire::WireText>, f_maxSourceFrameBytes: f64, f_maxSourceRecordsPerFrame: f64, f_maxRetainedRequests: f64, f_maxJournalBytes: f64, f_clientRuntimeTimeoutMs: f64, f_maxClientSourceBytes: f64, f_maxCordisNodes: f64, f_maxDisconnectedCordisTrees: f64)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_InspectorWorkerConfig{identity: std::rc::Rc::new(()), f_host, f_startPort, f_targetId, f_clientToken, f_clientOrigins, f_maxSourceFrameBytes, f_maxSourceRecordsPerFrame, f_maxRetainedRequests, f_maxJournalBytes, f_clientRuntimeTimeoutMs, f_maxClientSourceBytes, f_maxCordisNodes, f_maxDisconnectedCordisTrees})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_host(&self)->crate::public_types::S_b309a0134773b80571c2f1bc7e563fdcbd3786fa27e00f66ee7aff1ccd6a8a9e{self.0.borrow().f_host.clone()}
    pub fn f_startPort(&self)->f64{self.0.borrow().f_startPort.clone()}
    pub fn f_targetId(&self)->crate::wire::WireText{self.0.borrow().f_targetId.clone()}
    pub fn f_clientToken(&self)->crate::wire::WireText{self.0.borrow().f_clientToken.clone()}
    pub fn f_clientOrigins(&self)->super::ReadonlyArray<crate::wire::WireText>{self.0.borrow().f_clientOrigins.clone()}
    pub fn f_maxSourceFrameBytes(&self)->f64{self.0.borrow().f_maxSourceFrameBytes.clone()}
    pub fn f_maxSourceRecordsPerFrame(&self)->f64{self.0.borrow().f_maxSourceRecordsPerFrame.clone()}
    pub fn f_maxRetainedRequests(&self)->f64{self.0.borrow().f_maxRetainedRequests.clone()}
    pub fn f_maxJournalBytes(&self)->f64{self.0.borrow().f_maxJournalBytes.clone()}
    pub fn f_clientRuntimeTimeoutMs(&self)->f64{self.0.borrow().f_clientRuntimeTimeoutMs.clone()}
    pub fn f_maxClientSourceBytes(&self)->f64{self.0.borrow().f_maxClientSourceBytes.clone()}
    pub fn f_maxCordisNodes(&self)->f64{self.0.borrow().f_maxCordisNodes.clone()}
    pub fn f_maxDisconnectedCordisTrees(&self)->f64{self.0.borrow().f_maxDisconnectedCordisTrees.clone()}
}
pub struct F_InspectorWorkerConfig {
    f_host: crate::public_types::S_b309a0134773b80571c2f1bc7e563fdcbd3786fa27e00f66ee7aff1ccd6a8a9e,
    f_startPort: f64,
    f_targetId: crate::wire::WireText,
    f_clientToken: crate::wire::WireText,
    f_clientOrigins: super::FrozenArray<crate::wire::WireText>,
    f_maxSourceFrameBytes: f64,
    f_maxSourceRecordsPerFrame: f64,
    f_maxRetainedRequests: f64,
    f_maxJournalBytes: f64,
    f_clientRuntimeTimeoutMs: f64,
    f_maxClientSourceBytes: f64,
    f_maxCordisNodes: f64,
    f_maxDisconnectedCordisTrees: f64,
}
impl F_InspectorWorkerConfig {
    pub fn new(f_host: crate::public_types::S_b309a0134773b80571c2f1bc7e563fdcbd3786fa27e00f66ee7aff1ccd6a8a9e, f_startPort: f64, f_targetId: crate::wire::WireText, f_clientToken: crate::wire::WireText, f_clientOrigins: super::FrozenArray<crate::wire::WireText>, f_maxSourceFrameBytes: f64, f_maxSourceRecordsPerFrame: f64, f_maxRetainedRequests: f64, f_maxJournalBytes: f64, f_clientRuntimeTimeoutMs: f64, f_maxClientSourceBytes: f64, f_maxCordisNodes: f64, f_maxDisconnectedCordisTrees: f64)->Self{Self{f_host, f_startPort, f_targetId, f_clientToken, f_clientOrigins, f_maxSourceFrameBytes, f_maxSourceRecordsPerFrame, f_maxRetainedRequests, f_maxJournalBytes, f_clientRuntimeTimeoutMs, f_maxClientSourceBytes, f_maxCordisNodes, f_maxDisconnectedCordisTrees}}
    pub fn f_host(&self)->&crate::public_types::S_b309a0134773b80571c2f1bc7e563fdcbd3786fa27e00f66ee7aff1ccd6a8a9e{&self.f_host}
    pub fn f_startPort(&self)->&f64{&self.f_startPort}
    pub fn f_targetId(&self)->&crate::wire::WireText{&self.f_targetId}
    pub fn f_clientToken(&self)->&crate::wire::WireText{&self.f_clientToken}
    pub fn f_clientOrigins(&self)->&super::FrozenArray<crate::wire::WireText>{&self.f_clientOrigins}
    pub fn f_maxSourceFrameBytes(&self)->&f64{&self.f_maxSourceFrameBytes}
    pub fn f_maxSourceRecordsPerFrame(&self)->&f64{&self.f_maxSourceRecordsPerFrame}
    pub fn f_maxRetainedRequests(&self)->&f64{&self.f_maxRetainedRequests}
    pub fn f_maxJournalBytes(&self)->&f64{&self.f_maxJournalBytes}
    pub fn f_clientRuntimeTimeoutMs(&self)->&f64{&self.f_clientRuntimeTimeoutMs}
    pub fn f_maxClientSourceBytes(&self)->&f64{&self.f_maxClientSourceBytes}
    pub fn f_maxCordisNodes(&self)->&f64{&self.f_maxCordisNodes}
    pub fn f_maxDisconnectedCordisTrees(&self)->&f64{&self.f_maxDisconnectedCordisTrees}
}

struct D_InspectorWorkerBoot<P_0: Clone> {
    identity: std::rc::Rc<()>,
    f_config: crate::public_types::port_control_f66609f46662::T_InspectorWorkerConfig,
    f_hostSourcePort: P_0,
}
#[derive(Clone)] pub struct T_InspectorWorkerBoot<P_0: Clone>(std::rc::Rc<std::cell::RefCell<D_InspectorWorkerBoot<P_0>>>);
impl<P_0: Clone> T_InspectorWorkerBoot<P_0> {
    pub fn new(f_config: crate::public_types::port_control_f66609f46662::T_InspectorWorkerConfig, f_hostSourcePort: P_0)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_InspectorWorkerBoot{identity: std::rc::Rc::new(()), f_config, f_hostSourcePort})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_config(&self)->crate::public_types::port_control_f66609f46662::T_InspectorWorkerConfig{self.0.borrow().f_config.clone()}
    pub fn f_hostSourcePort(&self)->P_0{self.0.borrow().f_hostSourcePort.clone()}
}

struct D_InspectorWorkerShutdown {
    identity: std::rc::Rc<()>,
    f_type: crate::public_types::S_04ea3d989069b90038955749a5cb4a52d83887b7451d32c466fd358c96b0c5d5,
}
#[derive(Clone)] pub struct T_InspectorWorkerShutdown(std::rc::Rc<std::cell::RefCell<D_InspectorWorkerShutdown>>);
impl T_InspectorWorkerShutdown {
    pub fn new(f_type: crate::public_types::S_04ea3d989069b90038955749a5cb4a52d83887b7451d32c466fd358c96b0c5d5)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_InspectorWorkerShutdown{identity: std::rc::Rc::new(()), f_type})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_type(&self)->crate::public_types::S_04ea3d989069b90038955749a5cb4a52d83887b7451d32c466fd358c96b0c5d5{self.0.borrow().f_type.clone()}
}
pub struct F_InspectorWorkerShutdown {
    f_type: crate::public_types::S_04ea3d989069b90038955749a5cb4a52d83887b7451d32c466fd358c96b0c5d5,
}
impl F_InspectorWorkerShutdown {
    pub fn new(f_type: crate::public_types::S_04ea3d989069b90038955749a5cb4a52d83887b7451d32c466fd358c96b0c5d5)->Self{Self{f_type}}
    pub fn f_type(&self)->&crate::public_types::S_04ea3d989069b90038955749a5cb4a52d83887b7451d32c466fd358c96b0c5d5{&self.f_type}
}

pub type T_InspectorHostControl = crate::public_types::port_control_f66609f46662::T_InspectorWorkerShutdown;

struct D_InspectorWorkerReady {
    identity: std::rc::Rc<()>,
    f_type: crate::public_types::S_691faddd7b5f765ed84361b98922be8d50948ca2cfe6a95ad9e1fb405d32a34c,
    f_host: crate::wire::WireText,
    f_port: f64,
    f_targetId: crate::wire::WireText,
}
#[derive(Clone)] pub struct T_InspectorWorkerReady(std::rc::Rc<std::cell::RefCell<D_InspectorWorkerReady>>);
impl T_InspectorWorkerReady {
    pub fn new(f_type: crate::public_types::S_691faddd7b5f765ed84361b98922be8d50948ca2cfe6a95ad9e1fb405d32a34c, f_host: crate::wire::WireText, f_port: f64, f_targetId: crate::wire::WireText)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_InspectorWorkerReady{identity: std::rc::Rc::new(()), f_type, f_host, f_port, f_targetId})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_type(&self)->crate::public_types::S_691faddd7b5f765ed84361b98922be8d50948ca2cfe6a95ad9e1fb405d32a34c{self.0.borrow().f_type.clone()}
    pub fn f_host(&self)->crate::wire::WireText{self.0.borrow().f_host.clone()}
    pub fn f_port(&self)->f64{self.0.borrow().f_port.clone()}
    pub fn f_targetId(&self)->crate::wire::WireText{self.0.borrow().f_targetId.clone()}
}
pub struct F_InspectorWorkerReady {
    f_type: crate::public_types::S_691faddd7b5f765ed84361b98922be8d50948ca2cfe6a95ad9e1fb405d32a34c,
    f_host: crate::wire::WireText,
    f_port: f64,
    f_targetId: crate::wire::WireText,
}
impl F_InspectorWorkerReady {
    pub fn new(f_type: crate::public_types::S_691faddd7b5f765ed84361b98922be8d50948ca2cfe6a95ad9e1fb405d32a34c, f_host: crate::wire::WireText, f_port: f64, f_targetId: crate::wire::WireText)->Self{Self{f_type, f_host, f_port, f_targetId}}
    pub fn f_type(&self)->&crate::public_types::S_691faddd7b5f765ed84361b98922be8d50948ca2cfe6a95ad9e1fb405d32a34c{&self.f_type}
    pub fn f_host(&self)->&crate::wire::WireText{&self.f_host}
    pub fn f_port(&self)->&f64{&self.f_port}
    pub fn f_targetId(&self)->&crate::wire::WireText{&self.f_targetId}
}

struct D_InspectorWorkerFailure {
    identity: std::rc::Rc<()>,
    f_type: crate::public_types::S_a4e45d39032fc9551f62524186896e0dfeedd8c050807c79f9b1c0e265e403e6,
    f_message: crate::wire::WireText,
}
#[derive(Clone)] pub struct T_InspectorWorkerFailure(std::rc::Rc<std::cell::RefCell<D_InspectorWorkerFailure>>);
impl T_InspectorWorkerFailure {
    pub fn new(f_type: crate::public_types::S_a4e45d39032fc9551f62524186896e0dfeedd8c050807c79f9b1c0e265e403e6, f_message: crate::wire::WireText)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_InspectorWorkerFailure{identity: std::rc::Rc::new(()), f_type, f_message})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_type(&self)->crate::public_types::S_a4e45d39032fc9551f62524186896e0dfeedd8c050807c79f9b1c0e265e403e6{self.0.borrow().f_type.clone()}
    pub fn f_message(&self)->crate::wire::WireText{self.0.borrow().f_message.clone()}
}
pub struct F_InspectorWorkerFailure {
    f_type: crate::public_types::S_a4e45d39032fc9551f62524186896e0dfeedd8c050807c79f9b1c0e265e403e6,
    f_message: crate::wire::WireText,
}
impl F_InspectorWorkerFailure {
    pub fn new(f_type: crate::public_types::S_a4e45d39032fc9551f62524186896e0dfeedd8c050807c79f9b1c0e265e403e6, f_message: crate::wire::WireText)->Self{Self{f_type, f_message}}
    pub fn f_type(&self)->&crate::public_types::S_a4e45d39032fc9551f62524186896e0dfeedd8c050807c79f9b1c0e265e403e6{&self.f_type}
    pub fn f_message(&self)->&crate::wire::WireText{&self.f_message}
}

struct D_InspectorWorkerStopped {
    identity: std::rc::Rc<()>,
    f_type: crate::public_types::S_42f574d98821e8d90cdcfc8102b610aaf0a5ab47abacfbc8c0d4dce500030eef,
}
#[derive(Clone)] pub struct T_InspectorWorkerStopped(std::rc::Rc<std::cell::RefCell<D_InspectorWorkerStopped>>);
impl T_InspectorWorkerStopped {
    pub fn new(f_type: crate::public_types::S_42f574d98821e8d90cdcfc8102b610aaf0a5ab47abacfbc8c0d4dce500030eef)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_InspectorWorkerStopped{identity: std::rc::Rc::new(()), f_type})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_type(&self)->crate::public_types::S_42f574d98821e8d90cdcfc8102b610aaf0a5ab47abacfbc8c0d4dce500030eef{self.0.borrow().f_type.clone()}
}
pub struct F_InspectorWorkerStopped {
    f_type: crate::public_types::S_42f574d98821e8d90cdcfc8102b610aaf0a5ab47abacfbc8c0d4dce500030eef,
}
impl F_InspectorWorkerStopped {
    pub fn new(f_type: crate::public_types::S_42f574d98821e8d90cdcfc8102b610aaf0a5ab47abacfbc8c0d4dce500030eef)->Self{Self{f_type}}
    pub fn f_type(&self)->&crate::public_types::S_42f574d98821e8d90cdcfc8102b610aaf0a5ab47abacfbc8c0d4dce500030eef{&self.f_type}
}

#[derive(Clone)] pub enum U_InspectorWorkerControl_0 { V0(crate::public_types::port_control_f66609f46662::T_InspectorWorkerReady), V1(crate::public_types::port_control_f66609f46662::T_InspectorWorkerFailure), V2(crate::public_types::port_control_f66609f46662::T_InspectorWorkerStopped) }

pub enum R_U_InspectorWorkerControl_0 { V0(super::Snapshot<crate::public_types::port_control_f66609f46662::F_InspectorWorkerReady>), V1(super::Snapshot<crate::public_types::port_control_f66609f46662::F_InspectorWorkerFailure>), V2(super::Snapshot<crate::public_types::port_control_f66609f46662::F_InspectorWorkerStopped>) }

pub type T_InspectorWorkerControl = crate::public_types::port_control_f66609f46662::U_InspectorWorkerControl_0;

struct D_InspectorClientBootstrap {
    identity: std::rc::Rc<()>,
    f_endpoint: crate::wire::WireText,
    f_protocol: crate::wire::WireText,
    f_maxQueuedRecords: f64,
    f_maxQueuedBytes: f64,
    f_maxRecordsPerFrame: f64,
    f_maxFrameBytes: f64,
    f_reconnectBaseMs: f64,
    f_reconnectMaxMs: f64,
    f_queryTimeoutMs: f64,
    f_maxRuntimeObjectsPerSession: f64,
    f_maxRuntimePropertiesPerResult: f64,
    f_maxClientSourceBytes: f64,
    f_maxCordisNodes: f64,
}
#[derive(Clone)] pub struct T_InspectorClientBootstrap(std::rc::Rc<std::cell::RefCell<D_InspectorClientBootstrap>>);
impl T_InspectorClientBootstrap {
    pub fn new(f_endpoint: crate::wire::WireText, f_protocol: crate::wire::WireText, f_maxQueuedRecords: f64, f_maxQueuedBytes: f64, f_maxRecordsPerFrame: f64, f_maxFrameBytes: f64, f_reconnectBaseMs: f64, f_reconnectMaxMs: f64, f_queryTimeoutMs: f64, f_maxRuntimeObjectsPerSession: f64, f_maxRuntimePropertiesPerResult: f64, f_maxClientSourceBytes: f64, f_maxCordisNodes: f64)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_InspectorClientBootstrap{identity: std::rc::Rc::new(()), f_endpoint, f_protocol, f_maxQueuedRecords, f_maxQueuedBytes, f_maxRecordsPerFrame, f_maxFrameBytes, f_reconnectBaseMs, f_reconnectMaxMs, f_queryTimeoutMs, f_maxRuntimeObjectsPerSession, f_maxRuntimePropertiesPerResult, f_maxClientSourceBytes, f_maxCordisNodes})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_endpoint(&self)->crate::wire::WireText{self.0.borrow().f_endpoint.clone()}
    pub fn f_protocol(&self)->crate::wire::WireText{self.0.borrow().f_protocol.clone()}
    pub fn f_maxQueuedRecords(&self)->f64{self.0.borrow().f_maxQueuedRecords.clone()}
    pub fn f_maxQueuedBytes(&self)->f64{self.0.borrow().f_maxQueuedBytes.clone()}
    pub fn f_maxRecordsPerFrame(&self)->f64{self.0.borrow().f_maxRecordsPerFrame.clone()}
    pub fn f_maxFrameBytes(&self)->f64{self.0.borrow().f_maxFrameBytes.clone()}
    pub fn f_reconnectBaseMs(&self)->f64{self.0.borrow().f_reconnectBaseMs.clone()}
    pub fn f_reconnectMaxMs(&self)->f64{self.0.borrow().f_reconnectMaxMs.clone()}
    pub fn f_queryTimeoutMs(&self)->f64{self.0.borrow().f_queryTimeoutMs.clone()}
    pub fn f_maxRuntimeObjectsPerSession(&self)->f64{self.0.borrow().f_maxRuntimeObjectsPerSession.clone()}
    pub fn f_maxRuntimePropertiesPerResult(&self)->f64{self.0.borrow().f_maxRuntimePropertiesPerResult.clone()}
    pub fn f_maxClientSourceBytes(&self)->f64{self.0.borrow().f_maxClientSourceBytes.clone()}
    pub fn f_maxCordisNodes(&self)->f64{self.0.borrow().f_maxCordisNodes.clone()}
}
pub struct F_InspectorClientBootstrap {
    f_endpoint: crate::wire::WireText,
    f_protocol: crate::wire::WireText,
    f_maxQueuedRecords: f64,
    f_maxQueuedBytes: f64,
    f_maxRecordsPerFrame: f64,
    f_maxFrameBytes: f64,
    f_reconnectBaseMs: f64,
    f_reconnectMaxMs: f64,
    f_queryTimeoutMs: f64,
    f_maxRuntimeObjectsPerSession: f64,
    f_maxRuntimePropertiesPerResult: f64,
    f_maxClientSourceBytes: f64,
    f_maxCordisNodes: f64,
}
impl F_InspectorClientBootstrap {
    pub fn new(f_endpoint: crate::wire::WireText, f_protocol: crate::wire::WireText, f_maxQueuedRecords: f64, f_maxQueuedBytes: f64, f_maxRecordsPerFrame: f64, f_maxFrameBytes: f64, f_reconnectBaseMs: f64, f_reconnectMaxMs: f64, f_queryTimeoutMs: f64, f_maxRuntimeObjectsPerSession: f64, f_maxRuntimePropertiesPerResult: f64, f_maxClientSourceBytes: f64, f_maxCordisNodes: f64)->Self{Self{f_endpoint, f_protocol, f_maxQueuedRecords, f_maxQueuedBytes, f_maxRecordsPerFrame, f_maxFrameBytes, f_reconnectBaseMs, f_reconnectMaxMs, f_queryTimeoutMs, f_maxRuntimeObjectsPerSession, f_maxRuntimePropertiesPerResult, f_maxClientSourceBytes, f_maxCordisNodes}}
    pub fn f_endpoint(&self)->&crate::wire::WireText{&self.f_endpoint}
    pub fn f_protocol(&self)->&crate::wire::WireText{&self.f_protocol}
    pub fn f_maxQueuedRecords(&self)->&f64{&self.f_maxQueuedRecords}
    pub fn f_maxQueuedBytes(&self)->&f64{&self.f_maxQueuedBytes}
    pub fn f_maxRecordsPerFrame(&self)->&f64{&self.f_maxRecordsPerFrame}
    pub fn f_maxFrameBytes(&self)->&f64{&self.f_maxFrameBytes}
    pub fn f_reconnectBaseMs(&self)->&f64{&self.f_reconnectBaseMs}
    pub fn f_reconnectMaxMs(&self)->&f64{&self.f_reconnectMaxMs}
    pub fn f_queryTimeoutMs(&self)->&f64{&self.f_queryTimeoutMs}
    pub fn f_maxRuntimeObjectsPerSession(&self)->&f64{&self.f_maxRuntimeObjectsPerSession}
    pub fn f_maxRuntimePropertiesPerResult(&self)->&f64{&self.f_maxRuntimePropertiesPerResult}
    pub fn f_maxClientSourceBytes(&self)->&f64{&self.f_maxClientSourceBytes}
    pub fn f_maxCordisNodes(&self)->&f64{&self.f_maxCordisNodes}
}

