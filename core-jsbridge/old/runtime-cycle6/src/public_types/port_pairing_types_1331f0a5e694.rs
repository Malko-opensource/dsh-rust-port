#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_PairingCredential {
    identity: std::rc::Rc<()>,
    f_id: crate::brands::port_pairing_types_1331f0a5e694::T_PairingRequestId,
    f_secret: crate::wire::WireText,
}
#[derive(Clone)] pub struct T_PairingCredential(std::rc::Rc<std::cell::RefCell<D_PairingCredential>>);
impl T_PairingCredential {
    pub fn new(f_id: crate::brands::port_pairing_types_1331f0a5e694::T_PairingRequestId, f_secret: crate::wire::WireText)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_PairingCredential{identity: std::rc::Rc::new(()), f_id, f_secret})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_id(&self)->crate::brands::port_pairing_types_1331f0a5e694::T_PairingRequestId{self.0.borrow().f_id.clone()}
    pub fn f_secret(&self)->crate::wire::WireText{self.0.borrow().f_secret.clone()}
}
pub struct F_PairingCredential {
    f_id: crate::brands::port_pairing_types_1331f0a5e694::T_PairingRequestId,
    f_secret: crate::wire::WireText,
}
impl F_PairingCredential {
    pub fn new(f_id: crate::brands::port_pairing_types_1331f0a5e694::T_PairingRequestId, f_secret: crate::wire::WireText)->Self{Self{f_id, f_secret}}
    pub fn f_id(&self)->&crate::brands::port_pairing_types_1331f0a5e694::T_PairingRequestId{&self.f_id}
    pub fn f_secret(&self)->&crate::wire::WireText{&self.f_secret}
}

struct D_PendingPairingRequest {
    identity: std::rc::Rc<()>,
    f_id: crate::brands::port_pairing_types_1331f0a5e694::T_PairingRequestId,
    f_code: crate::wire::WireText,
    f_authority: crate::wire::WireText,
    f_sourceIp: super::Nullable<crate::wire::WireText>,
    f_expiresInMs: f64,
}
#[derive(Clone)] pub struct T_PendingPairingRequest(std::rc::Rc<std::cell::RefCell<D_PendingPairingRequest>>);
impl T_PendingPairingRequest {
    pub fn new(f_id: crate::brands::port_pairing_types_1331f0a5e694::T_PairingRequestId, f_code: crate::wire::WireText, f_authority: crate::wire::WireText, f_sourceIp: super::Nullable<crate::wire::WireText>, f_expiresInMs: f64)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_PendingPairingRequest{identity: std::rc::Rc::new(()), f_id, f_code, f_authority, f_sourceIp, f_expiresInMs})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_id(&self)->crate::brands::port_pairing_types_1331f0a5e694::T_PairingRequestId{self.0.borrow().f_id.clone()}
    pub fn f_code(&self)->crate::wire::WireText{self.0.borrow().f_code.clone()}
    pub fn f_authority(&self)->crate::wire::WireText{self.0.borrow().f_authority.clone()}
    pub fn f_sourceIp(&self)->super::Nullable<crate::wire::WireText>{self.0.borrow().f_sourceIp.clone()}
    pub fn f_expiresInMs(&self)->f64{self.0.borrow().f_expiresInMs.clone()}
}
pub struct F_PendingPairingRequest {
    f_id: crate::brands::port_pairing_types_1331f0a5e694::T_PairingRequestId,
    f_code: crate::wire::WireText,
    f_authority: crate::wire::WireText,
    f_sourceIp: super::Nullable<crate::wire::WireText>,
    f_expiresInMs: f64,
}
impl F_PendingPairingRequest {
    pub fn new(f_id: crate::brands::port_pairing_types_1331f0a5e694::T_PairingRequestId, f_code: crate::wire::WireText, f_authority: crate::wire::WireText, f_sourceIp: super::Nullable<crate::wire::WireText>, f_expiresInMs: f64)->Self{Self{f_id, f_code, f_authority, f_sourceIp, f_expiresInMs}}
    pub fn f_id(&self)->&crate::brands::port_pairing_types_1331f0a5e694::T_PairingRequestId{&self.f_id}
    pub fn f_code(&self)->&crate::wire::WireText{&self.f_code}
    pub fn f_authority(&self)->&crate::wire::WireText{&self.f_authority}
    pub fn f_sourceIp(&self)->&super::Nullable<crate::wire::WireText>{&self.f_sourceIp}
    pub fn f_expiresInMs(&self)->&f64{&self.f_expiresInMs}
}

struct D_PairingTicket {
    identity: std::rc::Rc<()>,
    f_id: crate::brands::port_pairing_types_1331f0a5e694::T_PairingRequestId,
    f_code: crate::wire::WireText,
    f_authority: crate::wire::WireText,
    f_sourceIp: super::Nullable<crate::wire::WireText>,
    f_expiresInMs: f64,
    f_secret: crate::wire::WireText,
    f_pollIntervalMs: f64,
}
#[derive(Clone)] pub struct T_PairingTicket(std::rc::Rc<std::cell::RefCell<D_PairingTicket>>);
impl T_PairingTicket {
    pub fn new(f_id: crate::brands::port_pairing_types_1331f0a5e694::T_PairingRequestId, f_code: crate::wire::WireText, f_authority: crate::wire::WireText, f_sourceIp: super::Nullable<crate::wire::WireText>, f_expiresInMs: f64, f_secret: crate::wire::WireText, f_pollIntervalMs: f64)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_PairingTicket{identity: std::rc::Rc::new(()), f_id, f_code, f_authority, f_sourceIp, f_expiresInMs, f_secret, f_pollIntervalMs})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_id(&self)->crate::brands::port_pairing_types_1331f0a5e694::T_PairingRequestId{self.0.borrow().f_id.clone()}
    pub fn f_code(&self)->crate::wire::WireText{self.0.borrow().f_code.clone()}
    pub fn f_authority(&self)->crate::wire::WireText{self.0.borrow().f_authority.clone()}
    pub fn f_sourceIp(&self)->super::Nullable<crate::wire::WireText>{self.0.borrow().f_sourceIp.clone()}
    pub fn f_expiresInMs(&self)->f64{self.0.borrow().f_expiresInMs.clone()}
    pub fn f_secret(&self)->crate::wire::WireText{self.0.borrow().f_secret.clone()}
    pub fn f_pollIntervalMs(&self)->f64{self.0.borrow().f_pollIntervalMs.clone()}
}
pub struct F_PairingTicket {
    f_id: crate::brands::port_pairing_types_1331f0a5e694::T_PairingRequestId,
    f_code: crate::wire::WireText,
    f_authority: crate::wire::WireText,
    f_sourceIp: super::Nullable<crate::wire::WireText>,
    f_expiresInMs: f64,
    f_secret: crate::wire::WireText,
    f_pollIntervalMs: f64,
}
impl F_PairingTicket {
    pub fn new(f_id: crate::brands::port_pairing_types_1331f0a5e694::T_PairingRequestId, f_code: crate::wire::WireText, f_authority: crate::wire::WireText, f_sourceIp: super::Nullable<crate::wire::WireText>, f_expiresInMs: f64, f_secret: crate::wire::WireText, f_pollIntervalMs: f64)->Self{Self{f_id, f_code, f_authority, f_sourceIp, f_expiresInMs, f_secret, f_pollIntervalMs}}
    pub fn f_id(&self)->&crate::brands::port_pairing_types_1331f0a5e694::T_PairingRequestId{&self.f_id}
    pub fn f_code(&self)->&crate::wire::WireText{&self.f_code}
    pub fn f_authority(&self)->&crate::wire::WireText{&self.f_authority}
    pub fn f_sourceIp(&self)->&super::Nullable<crate::wire::WireText>{&self.f_sourceIp}
    pub fn f_expiresInMs(&self)->&f64{&self.f_expiresInMs}
    pub fn f_secret(&self)->&crate::wire::WireText{&self.f_secret}
    pub fn f_pollIntervalMs(&self)->&f64{&self.f_pollIntervalMs}
}

struct D_PairingRequestsValue {
    identity: std::rc::Rc<()>,
    f_requests: super::ReadonlyArray<crate::public_types::port_pairing_types_1331f0a5e694::T_PendingPairingRequest>,
    f_pollIntervalMs: f64,
}
#[derive(Clone)] pub struct T_PairingRequestsValue(std::rc::Rc<std::cell::RefCell<D_PairingRequestsValue>>);
impl T_PairingRequestsValue {
    pub fn new(f_requests: super::ReadonlyArray<crate::public_types::port_pairing_types_1331f0a5e694::T_PendingPairingRequest>, f_pollIntervalMs: f64)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_PairingRequestsValue{identity: std::rc::Rc::new(()), f_requests, f_pollIntervalMs})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_requests(&self)->super::ReadonlyArray<crate::public_types::port_pairing_types_1331f0a5e694::T_PendingPairingRequest>{self.0.borrow().f_requests.clone()}
    pub fn f_pollIntervalMs(&self)->f64{self.0.borrow().f_pollIntervalMs.clone()}
}
pub struct F_PairingRequestsValue {
    f_requests: super::FrozenArray<super::Snapshot<crate::public_types::port_pairing_types_1331f0a5e694::F_PendingPairingRequest>>,
    f_pollIntervalMs: f64,
}
impl F_PairingRequestsValue {
    pub fn new(f_requests: super::FrozenArray<super::Snapshot<crate::public_types::port_pairing_types_1331f0a5e694::F_PendingPairingRequest>>, f_pollIntervalMs: f64)->Self{Self{f_requests, f_pollIntervalMs}}
    pub fn f_requests(&self)->&super::FrozenArray<super::Snapshot<crate::public_types::port_pairing_types_1331f0a5e694::F_PendingPairingRequest>>{&self.f_requests}
    pub fn f_pollIntervalMs(&self)->&f64{&self.f_pollIntervalMs}
}

pub use crate::brands::port_pairing_types_1331f0a5e694::T_PairingRequestId as T_PairingRequestId;

pub use crate::contracts::port_pairing_types_1331f0a5e694::T_PairingDecision as T_PairingDecision;

pub use crate::contracts::port_pairing_types_1331f0a5e694::T_PairingDecisionResult as T_PairingDecisionResult;

pub use crate::contracts::port_pairing_types_1331f0a5e694::T_PairingStatus as T_PairingStatus;

