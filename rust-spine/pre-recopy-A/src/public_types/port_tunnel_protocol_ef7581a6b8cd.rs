#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_TunnelShareSpec {
    identity: std::rc::Rc<()>,
    f_accessMode: crate::public_types::S_e19f125ad83f6f3e3112272a5d5e9b97fcbd7d0ba427e344044746dc9bb2d8ee,
    f_allowedSubjectIds: super::ReadonlyArray<crate::wire::WireText>,
    f_sessionMode: super::MaybeMissing<crate::public_types::S_42a1174ca55409b9a076ce52df3737e117d648ef23780afcadb77fe3502aef9d>,
    f_allowsFork: super::MaybeMissing<bool>,
    f_expiresAt: super::MaybeMissing<crate::wire::WireText>,
    f_connection: super::MaybeMissing<crate::public_types::port_tunnel_protocol_ef7581a6b8cd::T_ShareConnection>,
    f_shareId: crate::wire::WireText,
    f_sessionId: crate::wire::WireText,
    f_sessionTitle: crate::wire::WireText,
    f_relay: crate::wire::WireText,
    f_gatewayToken: crate::wire::WireText,
    f_ownerProviderId: super::MaybeMissing<crate::wire::WireText>,
    f_ownerTenantId: super::MaybeMissing<crate::wire::WireText>,
    f_ownerDisplayName: crate::wire::WireText,
    f_dshVersion: super::MaybeMissing<crate::wire::WireText>,
    f_platform: super::MaybeMissing<crate::contracts::port_tunnel_protocol_ef7581a6b8cd::T_LiveshareOwnerPlatform>,
    f_ownerInstanceId: super::MaybeMissing<crate::wire::WireText>,
    f_ownerCredential: super::MaybeMissing<crate::wire::WireText>,
}
#[derive(Clone)] pub struct T_TunnelShareSpec(std::rc::Rc<std::cell::RefCell<D_TunnelShareSpec>>);
impl T_TunnelShareSpec {
    pub fn new(f_accessMode: crate::public_types::S_e19f125ad83f6f3e3112272a5d5e9b97fcbd7d0ba427e344044746dc9bb2d8ee, f_allowedSubjectIds: super::ReadonlyArray<crate::wire::WireText>, f_sessionMode: super::MaybeMissing<crate::public_types::S_42a1174ca55409b9a076ce52df3737e117d648ef23780afcadb77fe3502aef9d>, f_allowsFork: super::MaybeMissing<bool>, f_expiresAt: super::MaybeMissing<crate::wire::WireText>, f_connection: super::MaybeMissing<crate::public_types::port_tunnel_protocol_ef7581a6b8cd::T_ShareConnection>, f_shareId: crate::wire::WireText, f_sessionId: crate::wire::WireText, f_sessionTitle: crate::wire::WireText, f_relay: crate::wire::WireText, f_gatewayToken: crate::wire::WireText, f_ownerProviderId: super::MaybeMissing<crate::wire::WireText>, f_ownerTenantId: super::MaybeMissing<crate::wire::WireText>, f_ownerDisplayName: crate::wire::WireText, f_dshVersion: super::MaybeMissing<crate::wire::WireText>, f_platform: super::MaybeMissing<crate::contracts::port_tunnel_protocol_ef7581a6b8cd::T_LiveshareOwnerPlatform>, f_ownerInstanceId: super::MaybeMissing<crate::wire::WireText>, f_ownerCredential: super::MaybeMissing<crate::wire::WireText>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_TunnelShareSpec{identity: std::rc::Rc::new(()), f_accessMode, f_allowedSubjectIds, f_sessionMode, f_allowsFork, f_expiresAt, f_connection, f_shareId, f_sessionId, f_sessionTitle, f_relay, f_gatewayToken, f_ownerProviderId, f_ownerTenantId, f_ownerDisplayName, f_dshVersion, f_platform, f_ownerInstanceId, f_ownerCredential})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_accessMode(&self)->crate::public_types::S_e19f125ad83f6f3e3112272a5d5e9b97fcbd7d0ba427e344044746dc9bb2d8ee{self.0.borrow().f_accessMode.clone()}
    pub fn f_allowedSubjectIds(&self)->super::ReadonlyArray<crate::wire::WireText>{self.0.borrow().f_allowedSubjectIds.clone()}
    pub fn f_sessionMode(&self)->super::MaybeMissing<crate::public_types::S_42a1174ca55409b9a076ce52df3737e117d648ef23780afcadb77fe3502aef9d>{self.0.borrow().f_sessionMode.clone()}
    pub fn f_allowsFork(&self)->super::MaybeMissing<bool>{self.0.borrow().f_allowsFork.clone()}
    pub fn f_expiresAt(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_expiresAt.clone()}
    pub fn f_connection(&self)->super::MaybeMissing<crate::public_types::port_tunnel_protocol_ef7581a6b8cd::T_ShareConnection>{self.0.borrow().f_connection.clone()}
    pub fn f_shareId(&self)->crate::wire::WireText{self.0.borrow().f_shareId.clone()}
    pub fn f_sessionId(&self)->crate::wire::WireText{self.0.borrow().f_sessionId.clone()}
    pub fn f_sessionTitle(&self)->crate::wire::WireText{self.0.borrow().f_sessionTitle.clone()}
    pub fn f_relay(&self)->crate::wire::WireText{self.0.borrow().f_relay.clone()}
    pub fn f_gatewayToken(&self)->crate::wire::WireText{self.0.borrow().f_gatewayToken.clone()}
    pub fn f_ownerProviderId(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_ownerProviderId.clone()}
    pub fn f_ownerTenantId(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_ownerTenantId.clone()}
    pub fn f_ownerDisplayName(&self)->crate::wire::WireText{self.0.borrow().f_ownerDisplayName.clone()}
    pub fn f_dshVersion(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_dshVersion.clone()}
    pub fn f_platform(&self)->super::MaybeMissing<crate::contracts::port_tunnel_protocol_ef7581a6b8cd::T_LiveshareOwnerPlatform>{self.0.borrow().f_platform.clone()}
    pub fn f_ownerInstanceId(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_ownerInstanceId.clone()}
    pub fn f_ownerCredential(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_ownerCredential.clone()}
}
pub struct F_TunnelShareSpec {
    f_accessMode: crate::public_types::S_e19f125ad83f6f3e3112272a5d5e9b97fcbd7d0ba427e344044746dc9bb2d8ee,
    f_allowedSubjectIds: super::FrozenArray<crate::wire::WireText>,
    f_sessionMode: super::MaybeMissing<crate::public_types::S_42a1174ca55409b9a076ce52df3737e117d648ef23780afcadb77fe3502aef9d>,
    f_allowsFork: super::MaybeMissing<bool>,
    f_expiresAt: super::MaybeMissing<crate::wire::WireText>,
    f_connection: super::MaybeMissing<super::Snapshot<crate::public_types::port_tunnel_protocol_ef7581a6b8cd::F_ShareConnection>>,
    f_shareId: crate::wire::WireText,
    f_sessionId: crate::wire::WireText,
    f_sessionTitle: crate::wire::WireText,
    f_relay: crate::wire::WireText,
    f_gatewayToken: crate::wire::WireText,
    f_ownerProviderId: super::MaybeMissing<crate::wire::WireText>,
    f_ownerTenantId: super::MaybeMissing<crate::wire::WireText>,
    f_ownerDisplayName: crate::wire::WireText,
    f_dshVersion: super::MaybeMissing<crate::wire::WireText>,
    f_platform: super::MaybeMissing<crate::contracts::port_tunnel_protocol_ef7581a6b8cd::T_LiveshareOwnerPlatform>,
    f_ownerInstanceId: super::MaybeMissing<crate::wire::WireText>,
    f_ownerCredential: super::MaybeMissing<crate::wire::WireText>,
}
impl F_TunnelShareSpec {
    pub fn new(f_accessMode: crate::public_types::S_e19f125ad83f6f3e3112272a5d5e9b97fcbd7d0ba427e344044746dc9bb2d8ee, f_allowedSubjectIds: super::FrozenArray<crate::wire::WireText>, f_sessionMode: super::MaybeMissing<crate::public_types::S_42a1174ca55409b9a076ce52df3737e117d648ef23780afcadb77fe3502aef9d>, f_allowsFork: super::MaybeMissing<bool>, f_expiresAt: super::MaybeMissing<crate::wire::WireText>, f_connection: super::MaybeMissing<super::Snapshot<crate::public_types::port_tunnel_protocol_ef7581a6b8cd::F_ShareConnection>>, f_shareId: crate::wire::WireText, f_sessionId: crate::wire::WireText, f_sessionTitle: crate::wire::WireText, f_relay: crate::wire::WireText, f_gatewayToken: crate::wire::WireText, f_ownerProviderId: super::MaybeMissing<crate::wire::WireText>, f_ownerTenantId: super::MaybeMissing<crate::wire::WireText>, f_ownerDisplayName: crate::wire::WireText, f_dshVersion: super::MaybeMissing<crate::wire::WireText>, f_platform: super::MaybeMissing<crate::contracts::port_tunnel_protocol_ef7581a6b8cd::T_LiveshareOwnerPlatform>, f_ownerInstanceId: super::MaybeMissing<crate::wire::WireText>, f_ownerCredential: super::MaybeMissing<crate::wire::WireText>)->Self{Self{f_accessMode, f_allowedSubjectIds, f_sessionMode, f_allowsFork, f_expiresAt, f_connection, f_shareId, f_sessionId, f_sessionTitle, f_relay, f_gatewayToken, f_ownerProviderId, f_ownerTenantId, f_ownerDisplayName, f_dshVersion, f_platform, f_ownerInstanceId, f_ownerCredential}}
    pub fn f_accessMode(&self)->&crate::public_types::S_e19f125ad83f6f3e3112272a5d5e9b97fcbd7d0ba427e344044746dc9bb2d8ee{&self.f_accessMode}
    pub fn f_allowedSubjectIds(&self)->&super::FrozenArray<crate::wire::WireText>{&self.f_allowedSubjectIds}
    pub fn f_sessionMode(&self)->&super::MaybeMissing<crate::public_types::S_42a1174ca55409b9a076ce52df3737e117d648ef23780afcadb77fe3502aef9d>{&self.f_sessionMode}
    pub fn f_allowsFork(&self)->&super::MaybeMissing<bool>{&self.f_allowsFork}
    pub fn f_expiresAt(&self)->&super::MaybeMissing<crate::wire::WireText>{&self.f_expiresAt}
    pub fn f_connection(&self)->&super::MaybeMissing<super::Snapshot<crate::public_types::port_tunnel_protocol_ef7581a6b8cd::F_ShareConnection>>{&self.f_connection}
    pub fn f_shareId(&self)->&crate::wire::WireText{&self.f_shareId}
    pub fn f_sessionId(&self)->&crate::wire::WireText{&self.f_sessionId}
    pub fn f_sessionTitle(&self)->&crate::wire::WireText{&self.f_sessionTitle}
    pub fn f_relay(&self)->&crate::wire::WireText{&self.f_relay}
    pub fn f_gatewayToken(&self)->&crate::wire::WireText{&self.f_gatewayToken}
    pub fn f_ownerProviderId(&self)->&super::MaybeMissing<crate::wire::WireText>{&self.f_ownerProviderId}
    pub fn f_ownerTenantId(&self)->&super::MaybeMissing<crate::wire::WireText>{&self.f_ownerTenantId}
    pub fn f_ownerDisplayName(&self)->&crate::wire::WireText{&self.f_ownerDisplayName}
    pub fn f_dshVersion(&self)->&super::MaybeMissing<crate::wire::WireText>{&self.f_dshVersion}
    pub fn f_platform(&self)->&super::MaybeMissing<crate::contracts::port_tunnel_protocol_ef7581a6b8cd::T_LiveshareOwnerPlatform>{&self.f_platform}
    pub fn f_ownerInstanceId(&self)->&super::MaybeMissing<crate::wire::WireText>{&self.f_ownerInstanceId}
    pub fn f_ownerCredential(&self)->&super::MaybeMissing<crate::wire::WireText>{&self.f_ownerCredential}
}

struct D_ShareConnection {
    identity: std::rc::Rc<()>,
    f_mode: crate::public_types::S_141f13e8507367689214fe54726101c8924c80c11d9b74b86597c2d493037259,
}
#[derive(Clone)] pub struct T_ShareConnection(std::rc::Rc<std::cell::RefCell<D_ShareConnection>>);
impl T_ShareConnection {
    pub fn new(f_mode: crate::public_types::S_141f13e8507367689214fe54726101c8924c80c11d9b74b86597c2d493037259)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ShareConnection{identity: std::rc::Rc::new(()), f_mode})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_mode(&self)->crate::public_types::S_141f13e8507367689214fe54726101c8924c80c11d9b74b86597c2d493037259{self.0.borrow().f_mode.clone()}
}
pub struct F_ShareConnection {
    f_mode: crate::public_types::S_141f13e8507367689214fe54726101c8924c80c11d9b74b86597c2d493037259,
}
impl F_ShareConnection {
    pub fn new(f_mode: crate::public_types::S_141f13e8507367689214fe54726101c8924c80c11d9b74b86597c2d493037259)->Self{Self{f_mode}}
    pub fn f_mode(&self)->&crate::public_types::S_141f13e8507367689214fe54726101c8924c80c11d9b74b86597c2d493037259{&self.f_mode}
}

struct B_N_TunnelWorkerCommand_1 {
    identity: std::rc::Rc<()>,
    f_type: crate::public_types::S_0434cecca099a1f697e432788ac5704fe8b8165557b3c57bc5ba7d81df517df1,
    f_registrationToken: crate::brands::port_tunnel_protocol_ef7581a6b8cd::T_TunnelRegistrationToken,
    f_share: crate::public_types::port_tunnel_protocol_ef7581a6b8cd::T_TunnelShareSpec,
}
#[derive(Clone)] pub struct N_TunnelWorkerCommand_1(std::rc::Rc<std::cell::RefCell<B_N_TunnelWorkerCommand_1>>);
impl N_TunnelWorkerCommand_1 {
    pub fn new(f_type: crate::public_types::S_0434cecca099a1f697e432788ac5704fe8b8165557b3c57bc5ba7d81df517df1, f_registrationToken: crate::brands::port_tunnel_protocol_ef7581a6b8cd::T_TunnelRegistrationToken, f_share: crate::public_types::port_tunnel_protocol_ef7581a6b8cd::T_TunnelShareSpec)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_TunnelWorkerCommand_1{identity: std::rc::Rc::new(()), f_type, f_registrationToken, f_share})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_type(&self)->crate::public_types::S_0434cecca099a1f697e432788ac5704fe8b8165557b3c57bc5ba7d81df517df1{self.0.borrow().f_type.clone()}
    pub fn f_registrationToken(&self)->crate::brands::port_tunnel_protocol_ef7581a6b8cd::T_TunnelRegistrationToken{self.0.borrow().f_registrationToken.clone()}
    pub fn f_share(&self)->crate::public_types::port_tunnel_protocol_ef7581a6b8cd::T_TunnelShareSpec{self.0.borrow().f_share.clone()}
}
pub struct Z_N_TunnelWorkerCommand_1 {
    f_type: crate::public_types::S_0434cecca099a1f697e432788ac5704fe8b8165557b3c57bc5ba7d81df517df1,
    f_registrationToken: crate::brands::port_tunnel_protocol_ef7581a6b8cd::T_TunnelRegistrationToken,
    f_share: super::Snapshot<crate::public_types::port_tunnel_protocol_ef7581a6b8cd::F_TunnelShareSpec>,
}
impl Z_N_TunnelWorkerCommand_1 {
    pub fn new(f_type: crate::public_types::S_0434cecca099a1f697e432788ac5704fe8b8165557b3c57bc5ba7d81df517df1, f_registrationToken: crate::brands::port_tunnel_protocol_ef7581a6b8cd::T_TunnelRegistrationToken, f_share: super::Snapshot<crate::public_types::port_tunnel_protocol_ef7581a6b8cd::F_TunnelShareSpec>)->Self{Self{f_type, f_registrationToken, f_share}}
    pub fn f_type(&self)->&crate::public_types::S_0434cecca099a1f697e432788ac5704fe8b8165557b3c57bc5ba7d81df517df1{&self.f_type}
    pub fn f_registrationToken(&self)->&crate::brands::port_tunnel_protocol_ef7581a6b8cd::T_TunnelRegistrationToken{&self.f_registrationToken}
    pub fn f_share(&self)->&super::Snapshot<crate::public_types::port_tunnel_protocol_ef7581a6b8cd::F_TunnelShareSpec>{&self.f_share}
}

struct B_N_TunnelWorkerCommand_2 {
    identity: std::rc::Rc<()>,
    f_type: crate::public_types::S_2a09fbcefd4fc79fc7bd7dc9e4066b924e35d14793ba2537398478b9aeee5357,
    f_shareId: crate::wire::WireText,
}
#[derive(Clone)] pub struct N_TunnelWorkerCommand_2(std::rc::Rc<std::cell::RefCell<B_N_TunnelWorkerCommand_2>>);
impl N_TunnelWorkerCommand_2 {
    pub fn new(f_type: crate::public_types::S_2a09fbcefd4fc79fc7bd7dc9e4066b924e35d14793ba2537398478b9aeee5357, f_shareId: crate::wire::WireText)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_TunnelWorkerCommand_2{identity: std::rc::Rc::new(()), f_type, f_shareId})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_type(&self)->crate::public_types::S_2a09fbcefd4fc79fc7bd7dc9e4066b924e35d14793ba2537398478b9aeee5357{self.0.borrow().f_type.clone()}
    pub fn f_shareId(&self)->crate::wire::WireText{self.0.borrow().f_shareId.clone()}
}
pub struct Z_N_TunnelWorkerCommand_2 {
    f_type: crate::public_types::S_2a09fbcefd4fc79fc7bd7dc9e4066b924e35d14793ba2537398478b9aeee5357,
    f_shareId: crate::wire::WireText,
}
impl Z_N_TunnelWorkerCommand_2 {
    pub fn new(f_type: crate::public_types::S_2a09fbcefd4fc79fc7bd7dc9e4066b924e35d14793ba2537398478b9aeee5357, f_shareId: crate::wire::WireText)->Self{Self{f_type, f_shareId}}
    pub fn f_type(&self)->&crate::public_types::S_2a09fbcefd4fc79fc7bd7dc9e4066b924e35d14793ba2537398478b9aeee5357{&self.f_type}
    pub fn f_shareId(&self)->&crate::wire::WireText{&self.f_shareId}
}

struct B_N_TunnelWorkerCommand_3 {
    identity: std::rc::Rc<()>,
    f_type: crate::public_types::S_5116883a52e62e68d14066354e727b6da3145e75986715581e98b173ce6ba124,
    f_registrationToken: crate::brands::port_tunnel_protocol_ef7581a6b8cd::T_TunnelRegistrationToken,
    f_token: crate::brands::port_tunnel_protocol_ef7581a6b8cd::T_TunnelRequestToken,
    f_id: f64,
    f_shareId: crate::wire::WireText,
    f_status: f64,
    f_body: super::MaybeMissing<super::Unknown>,
}
#[derive(Clone)] pub struct N_TunnelWorkerCommand_3(std::rc::Rc<std::cell::RefCell<B_N_TunnelWorkerCommand_3>>);
impl N_TunnelWorkerCommand_3 {
    pub fn new(f_type: crate::public_types::S_5116883a52e62e68d14066354e727b6da3145e75986715581e98b173ce6ba124, f_registrationToken: crate::brands::port_tunnel_protocol_ef7581a6b8cd::T_TunnelRegistrationToken, f_token: crate::brands::port_tunnel_protocol_ef7581a6b8cd::T_TunnelRequestToken, f_id: f64, f_shareId: crate::wire::WireText, f_status: f64, f_body: super::MaybeMissing<super::Unknown>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_TunnelWorkerCommand_3{identity: std::rc::Rc::new(()), f_type, f_registrationToken, f_token, f_id, f_shareId, f_status, f_body})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_type(&self)->crate::public_types::S_5116883a52e62e68d14066354e727b6da3145e75986715581e98b173ce6ba124{self.0.borrow().f_type.clone()}
    pub fn f_registrationToken(&self)->crate::brands::port_tunnel_protocol_ef7581a6b8cd::T_TunnelRegistrationToken{self.0.borrow().f_registrationToken.clone()}
    pub fn f_token(&self)->crate::brands::port_tunnel_protocol_ef7581a6b8cd::T_TunnelRequestToken{self.0.borrow().f_token.clone()}
    pub fn f_id(&self)->f64{self.0.borrow().f_id.clone()}
    pub fn f_shareId(&self)->crate::wire::WireText{self.0.borrow().f_shareId.clone()}
    pub fn f_status(&self)->f64{self.0.borrow().f_status.clone()}
    pub fn f_body(&self)->super::MaybeMissing<super::Unknown>{self.0.borrow().f_body.clone()}
}

struct B_N_TunnelWorkerCommand_4 {
    identity: std::rc::Rc<()>,
    f_type: crate::public_types::S_04ea3d989069b90038955749a5cb4a52d83887b7451d32c466fd358c96b0c5d5,
}
#[derive(Clone)] pub struct N_TunnelWorkerCommand_4(std::rc::Rc<std::cell::RefCell<B_N_TunnelWorkerCommand_4>>);
impl N_TunnelWorkerCommand_4 {
    pub fn new(f_type: crate::public_types::S_04ea3d989069b90038955749a5cb4a52d83887b7451d32c466fd358c96b0c5d5)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_TunnelWorkerCommand_4{identity: std::rc::Rc::new(()), f_type})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_type(&self)->crate::public_types::S_04ea3d989069b90038955749a5cb4a52d83887b7451d32c466fd358c96b0c5d5{self.0.borrow().f_type.clone()}
}
pub struct Z_N_TunnelWorkerCommand_4 {
    f_type: crate::public_types::S_04ea3d989069b90038955749a5cb4a52d83887b7451d32c466fd358c96b0c5d5,
}
impl Z_N_TunnelWorkerCommand_4 {
    pub fn new(f_type: crate::public_types::S_04ea3d989069b90038955749a5cb4a52d83887b7451d32c466fd358c96b0c5d5)->Self{Self{f_type}}
    pub fn f_type(&self)->&crate::public_types::S_04ea3d989069b90038955749a5cb4a52d83887b7451d32c466fd358c96b0c5d5{&self.f_type}
}

#[derive(Clone)] pub enum U_TunnelWorkerCommand_0 { V0(crate::public_types::port_tunnel_protocol_ef7581a6b8cd::N_TunnelWorkerCommand_1), V1(crate::public_types::port_tunnel_protocol_ef7581a6b8cd::N_TunnelWorkerCommand_2), V2(crate::public_types::port_tunnel_protocol_ef7581a6b8cd::N_TunnelWorkerCommand_3), V3(crate::public_types::port_tunnel_protocol_ef7581a6b8cd::N_TunnelWorkerCommand_4) }

pub type T_TunnelWorkerCommand = crate::public_types::port_tunnel_protocol_ef7581a6b8cd::U_TunnelWorkerCommand_0;

struct D_ShareRpcFrame {
    identity: std::rc::Rc<()>,
    f_type: crate::public_types::S_611225c8c24462efe78a3b1c09526c9a865220621cdc53490e5afb0f130668f1,
    f_id: f64,
    f_body: super::Unknown,
    f_actor: crate::public_types::port_tunnel_protocol_ef7581a6b8cd::T_ShareRpcActor,
}
#[derive(Clone)] pub struct T_ShareRpcFrame(std::rc::Rc<std::cell::RefCell<D_ShareRpcFrame>>);
impl T_ShareRpcFrame {
    pub fn new(f_type: crate::public_types::S_611225c8c24462efe78a3b1c09526c9a865220621cdc53490e5afb0f130668f1, f_id: f64, f_body: super::Unknown, f_actor: crate::public_types::port_tunnel_protocol_ef7581a6b8cd::T_ShareRpcActor)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ShareRpcFrame{identity: std::rc::Rc::new(()), f_type, f_id, f_body, f_actor})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_type(&self)->crate::public_types::S_611225c8c24462efe78a3b1c09526c9a865220621cdc53490e5afb0f130668f1{self.0.borrow().f_type.clone()}
    pub fn f_id(&self)->f64{self.0.borrow().f_id.clone()}
    pub fn f_body(&self)->super::Unknown{self.0.borrow().f_body.clone()}
    pub fn f_actor(&self)->crate::public_types::port_tunnel_protocol_ef7581a6b8cd::T_ShareRpcActor{self.0.borrow().f_actor.clone()}
}

struct D_ShareRpcActor {
    identity: std::rc::Rc<()>,
    f_providerId: crate::wire::WireText,
    f_tenantId: crate::wire::WireText,
    f_subjectId: crate::wire::WireText,
    f_displayName: super::MaybeMissing<crate::wire::WireText>,
    f_credential: super::MaybeMissing<crate::wire::WireText>,
}
#[derive(Clone)] pub struct T_ShareRpcActor(std::rc::Rc<std::cell::RefCell<D_ShareRpcActor>>);
impl T_ShareRpcActor {
    pub fn new(f_providerId: crate::wire::WireText, f_tenantId: crate::wire::WireText, f_subjectId: crate::wire::WireText, f_displayName: super::MaybeMissing<crate::wire::WireText>, f_credential: super::MaybeMissing<crate::wire::WireText>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ShareRpcActor{identity: std::rc::Rc::new(()), f_providerId, f_tenantId, f_subjectId, f_displayName, f_credential})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_providerId(&self)->crate::wire::WireText{self.0.borrow().f_providerId.clone()}
    pub fn f_tenantId(&self)->crate::wire::WireText{self.0.borrow().f_tenantId.clone()}
    pub fn f_subjectId(&self)->crate::wire::WireText{self.0.borrow().f_subjectId.clone()}
    pub fn f_displayName(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_displayName.clone()}
    pub fn f_credential(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_credential.clone()}
}
pub struct F_ShareRpcActor {
    f_providerId: crate::wire::WireText,
    f_tenantId: crate::wire::WireText,
    f_subjectId: crate::wire::WireText,
    f_displayName: super::MaybeMissing<crate::wire::WireText>,
    f_credential: super::MaybeMissing<crate::wire::WireText>,
}
impl F_ShareRpcActor {
    pub fn new(f_providerId: crate::wire::WireText, f_tenantId: crate::wire::WireText, f_subjectId: crate::wire::WireText, f_displayName: super::MaybeMissing<crate::wire::WireText>, f_credential: super::MaybeMissing<crate::wire::WireText>)->Self{Self{f_providerId, f_tenantId, f_subjectId, f_displayName, f_credential}}
    pub fn f_providerId(&self)->&crate::wire::WireText{&self.f_providerId}
    pub fn f_tenantId(&self)->&crate::wire::WireText{&self.f_tenantId}
    pub fn f_subjectId(&self)->&crate::wire::WireText{&self.f_subjectId}
    pub fn f_displayName(&self)->&super::MaybeMissing<crate::wire::WireText>{&self.f_displayName}
    pub fn f_credential(&self)->&super::MaybeMissing<crate::wire::WireText>{&self.f_credential}
}

struct D_ShareRpcResFrame {
    identity: std::rc::Rc<()>,
    f_type: crate::public_types::S_1c9448e108d3aa3501b64441d3b74d2ccf6eb51d291968a9730a28015136607b,
    f_id: f64,
    f_status: f64,
    f_body: super::MaybeMissing<super::Unknown>,
}
#[derive(Clone)] pub struct T_ShareRpcResFrame(std::rc::Rc<std::cell::RefCell<D_ShareRpcResFrame>>);
impl T_ShareRpcResFrame {
    pub fn new(f_type: crate::public_types::S_1c9448e108d3aa3501b64441d3b74d2ccf6eb51d291968a9730a28015136607b, f_id: f64, f_status: f64, f_body: super::MaybeMissing<super::Unknown>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ShareRpcResFrame{identity: std::rc::Rc::new(()), f_type, f_id, f_status, f_body})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_type(&self)->crate::public_types::S_1c9448e108d3aa3501b64441d3b74d2ccf6eb51d291968a9730a28015136607b{self.0.borrow().f_type.clone()}
    pub fn f_id(&self)->f64{self.0.borrow().f_id.clone()}
    pub fn f_status(&self)->f64{self.0.borrow().f_status.clone()}
    pub fn f_body(&self)->super::MaybeMissing<super::Unknown>{self.0.borrow().f_body.clone()}
}

