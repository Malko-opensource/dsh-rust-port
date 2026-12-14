#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_ImSessionSpec {
    identity: std::rc::Rc<()>,
    f_key: crate::wire::WireText,
    f_owner: crate::wire::WireText,
    f_composition: crate::public_types::port_api_56c75594055e::T_ImComposition,
    f_bindings: super::NativeArray<crate::public_types::port_api_56c75594055e::T_ImBinding>,
    f_output: super::MaybeMissing<crate::wire::WireText>,
    f_parent: super::MaybeMissing<crate::brands::port_types_22a48cfd3f08::T_SessionId>,
    f_ephemeral: super::MaybeMissing<bool>,
    f_meta: super::MaybeMissing<super::Dictionary<super::Unknown>>,
}
#[derive(Clone)] pub struct T_ImSessionSpec(std::rc::Rc<std::cell::RefCell<D_ImSessionSpec>>);
impl T_ImSessionSpec {
    pub fn new(f_key: crate::wire::WireText, f_owner: crate::wire::WireText, f_composition: crate::public_types::port_api_56c75594055e::T_ImComposition, f_bindings: super::NativeArray<crate::public_types::port_api_56c75594055e::T_ImBinding>, f_output: super::MaybeMissing<crate::wire::WireText>, f_parent: super::MaybeMissing<crate::brands::port_types_22a48cfd3f08::T_SessionId>, f_ephemeral: super::MaybeMissing<bool>, f_meta: super::MaybeMissing<super::Dictionary<super::Unknown>>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ImSessionSpec{identity: std::rc::Rc::new(()), f_key, f_owner, f_composition, f_bindings, f_output, f_parent, f_ephemeral, f_meta})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_key(&self)->crate::wire::WireText{self.0.borrow().f_key.clone()}
    pub fn set_f_key(&self,value:crate::wire::WireText){self.0.borrow_mut().f_key=value;}
    pub fn f_owner(&self)->crate::wire::WireText{self.0.borrow().f_owner.clone()}
    pub fn set_f_owner(&self,value:crate::wire::WireText){self.0.borrow_mut().f_owner=value;}
    pub fn f_composition(&self)->crate::public_types::port_api_56c75594055e::T_ImComposition{self.0.borrow().f_composition.clone()}
    pub fn set_f_composition(&self,value:crate::public_types::port_api_56c75594055e::T_ImComposition){self.0.borrow_mut().f_composition=value;}
    pub fn f_bindings(&self)->super::NativeArray<crate::public_types::port_api_56c75594055e::T_ImBinding>{self.0.borrow().f_bindings.clone()}
    pub fn set_f_bindings(&self,value:super::NativeArray<crate::public_types::port_api_56c75594055e::T_ImBinding>){self.0.borrow_mut().f_bindings=value;}
    pub fn f_output(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_output.clone()}
    pub fn set_f_output(&self,value:super::MaybeMissing<crate::wire::WireText>){self.0.borrow_mut().f_output=value;}
    pub fn f_parent(&self)->super::MaybeMissing<crate::brands::port_types_22a48cfd3f08::T_SessionId>{self.0.borrow().f_parent.clone()}
    pub fn set_f_parent(&self,value:super::MaybeMissing<crate::brands::port_types_22a48cfd3f08::T_SessionId>){self.0.borrow_mut().f_parent=value;}
    pub fn f_ephemeral(&self)->super::MaybeMissing<bool>{self.0.borrow().f_ephemeral.clone()}
    pub fn set_f_ephemeral(&self,value:super::MaybeMissing<bool>){self.0.borrow_mut().f_ephemeral=value;}
    pub fn f_meta(&self)->super::MaybeMissing<super::Dictionary<super::Unknown>>{self.0.borrow().f_meta.clone()}
    pub fn set_f_meta(&self,value:super::MaybeMissing<super::Dictionary<super::Unknown>>){self.0.borrow_mut().f_meta=value;}
}

struct D_ImComposition {
    identity: std::rc::Rc<()>,
    f_agentPreset: crate::wire::WireText,
    f_cwd: crate::wire::WireText,
    f_provider: crate::wire::WireText,
    f_model: crate::wire::WireText,
    f_restrict: super::MaybeMissing<crate::public_types::port_contracts_1ec37cc93711::T_ToolRestriction>,
}
#[derive(Clone)] pub struct T_ImComposition(std::rc::Rc<std::cell::RefCell<D_ImComposition>>);
impl T_ImComposition {
    pub fn new(f_agentPreset: crate::wire::WireText, f_cwd: crate::wire::WireText, f_provider: crate::wire::WireText, f_model: crate::wire::WireText, f_restrict: super::MaybeMissing<crate::public_types::port_contracts_1ec37cc93711::T_ToolRestriction>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ImComposition{identity: std::rc::Rc::new(()), f_agentPreset, f_cwd, f_provider, f_model, f_restrict})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_agentPreset(&self)->crate::wire::WireText{self.0.borrow().f_agentPreset.clone()}
    pub fn set_f_agentPreset(&self,value:crate::wire::WireText){self.0.borrow_mut().f_agentPreset=value;}
    pub fn f_cwd(&self)->crate::wire::WireText{self.0.borrow().f_cwd.clone()}
    pub fn set_f_cwd(&self,value:crate::wire::WireText){self.0.borrow_mut().f_cwd=value;}
    pub fn f_provider(&self)->crate::wire::WireText{self.0.borrow().f_provider.clone()}
    pub fn set_f_provider(&self,value:crate::wire::WireText){self.0.borrow_mut().f_provider=value;}
    pub fn f_model(&self)->crate::wire::WireText{self.0.borrow().f_model.clone()}
    pub fn set_f_model(&self,value:crate::wire::WireText){self.0.borrow_mut().f_model=value;}
    pub fn f_restrict(&self)->super::MaybeMissing<crate::public_types::port_contracts_1ec37cc93711::T_ToolRestriction>{self.0.borrow().f_restrict.clone()}
    pub fn set_f_restrict(&self,value:super::MaybeMissing<crate::public_types::port_contracts_1ec37cc93711::T_ToolRestriction>){self.0.borrow_mut().f_restrict=value;}
}
pub struct F_ImComposition {
    f_agentPreset: crate::wire::WireText,
    f_cwd: crate::wire::WireText,
    f_provider: crate::wire::WireText,
    f_model: crate::wire::WireText,
    f_restrict: super::MaybeMissing<super::Snapshot<crate::public_types::port_contracts_1ec37cc93711::F_ToolRestriction>>,
}
impl F_ImComposition {
    pub fn new(f_agentPreset: crate::wire::WireText, f_cwd: crate::wire::WireText, f_provider: crate::wire::WireText, f_model: crate::wire::WireText, f_restrict: super::MaybeMissing<super::Snapshot<crate::public_types::port_contracts_1ec37cc93711::F_ToolRestriction>>)->Self{Self{f_agentPreset, f_cwd, f_provider, f_model, f_restrict}}
    pub fn f_agentPreset(&self)->&crate::wire::WireText{&self.f_agentPreset}
    pub fn f_cwd(&self)->&crate::wire::WireText{&self.f_cwd}
    pub fn f_provider(&self)->&crate::wire::WireText{&self.f_provider}
    pub fn f_model(&self)->&crate::wire::WireText{&self.f_model}
    pub fn f_restrict(&self)->&super::MaybeMissing<super::Snapshot<crate::public_types::port_contracts_1ec37cc93711::F_ToolRestriction>>{&self.f_restrict}
}

struct D_ImBinding {
    identity: std::rc::Rc<()>,
    f_chat: crate::brands::port_api_56c75594055e::T_ImChatKey,
    f_writable: bool,
    f_home: super::MaybeMissing<bool>,
    f_thread: super::MaybeMissing<crate::wire::WireText>,
}
#[derive(Clone)] pub struct T_ImBinding(std::rc::Rc<std::cell::RefCell<D_ImBinding>>);
impl T_ImBinding {
    pub fn new(f_chat: crate::brands::port_api_56c75594055e::T_ImChatKey, f_writable: bool, f_home: super::MaybeMissing<bool>, f_thread: super::MaybeMissing<crate::wire::WireText>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ImBinding{identity: std::rc::Rc::new(()), f_chat, f_writable, f_home, f_thread})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_chat(&self)->crate::brands::port_api_56c75594055e::T_ImChatKey{self.0.borrow().f_chat.clone()}
    pub fn set_f_chat(&self,value:crate::brands::port_api_56c75594055e::T_ImChatKey){self.0.borrow_mut().f_chat=value;}
    pub fn f_writable(&self)->bool{self.0.borrow().f_writable.clone()}
    pub fn set_f_writable(&self,value:bool){self.0.borrow_mut().f_writable=value;}
    pub fn f_home(&self)->super::MaybeMissing<bool>{self.0.borrow().f_home.clone()}
    pub fn set_f_home(&self,value:super::MaybeMissing<bool>){self.0.borrow_mut().f_home=value;}
    pub fn f_thread(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_thread.clone()}
    pub fn set_f_thread(&self,value:super::MaybeMissing<crate::wire::WireText>){self.0.borrow_mut().f_thread=value;}
}
pub struct F_ImBinding {
    f_chat: crate::brands::port_api_56c75594055e::T_ImChatKey,
    f_writable: bool,
    f_home: super::MaybeMissing<bool>,
    f_thread: super::MaybeMissing<crate::wire::WireText>,
}
impl F_ImBinding {
    pub fn new(f_chat: crate::brands::port_api_56c75594055e::T_ImChatKey, f_writable: bool, f_home: super::MaybeMissing<bool>, f_thread: super::MaybeMissing<crate::wire::WireText>)->Self{Self{f_chat, f_writable, f_home, f_thread}}
    pub fn f_chat(&self)->&crate::brands::port_api_56c75594055e::T_ImChatKey{&self.f_chat}
    pub fn f_writable(&self)->&bool{&self.f_writable}
    pub fn f_home(&self)->&super::MaybeMissing<bool>{&self.f_home}
    pub fn f_thread(&self)->&super::MaybeMissing<crate::wire::WireText>{&self.f_thread}
}

struct D_ImSessionRecord {
    identity: std::rc::Rc<()>,
    f_key: crate::wire::WireText,
    f_owner: crate::wire::WireText,
    f_composition: crate::public_types::port_api_56c75594055e::T_ImComposition,
    f_bindings: super::NativeArray<crate::public_types::port_api_56c75594055e::T_ImBinding>,
    f_output: super::MaybeMissing<crate::wire::WireText>,
    f_parent: super::MaybeMissing<crate::brands::port_types_22a48cfd3f08::T_SessionId>,
    f_ephemeral: super::MaybeMissing<bool>,
    f_meta: super::MaybeMissing<super::Dictionary<super::Unknown>>,
    f_sessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId,
    f_generation: f64,
    f_createdAt: f64,
    f_lastActiveAt: f64,
}
#[derive(Clone)] pub struct T_ImSessionRecord(std::rc::Rc<std::cell::RefCell<D_ImSessionRecord>>);
impl T_ImSessionRecord {
    pub fn new(f_key: crate::wire::WireText, f_owner: crate::wire::WireText, f_composition: crate::public_types::port_api_56c75594055e::T_ImComposition, f_bindings: super::NativeArray<crate::public_types::port_api_56c75594055e::T_ImBinding>, f_output: super::MaybeMissing<crate::wire::WireText>, f_parent: super::MaybeMissing<crate::brands::port_types_22a48cfd3f08::T_SessionId>, f_ephemeral: super::MaybeMissing<bool>, f_meta: super::MaybeMissing<super::Dictionary<super::Unknown>>, f_sessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId, f_generation: f64, f_createdAt: f64, f_lastActiveAt: f64)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ImSessionRecord{identity: std::rc::Rc::new(()), f_key, f_owner, f_composition, f_bindings, f_output, f_parent, f_ephemeral, f_meta, f_sessionId, f_generation, f_createdAt, f_lastActiveAt})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_key(&self)->crate::wire::WireText{self.0.borrow().f_key.clone()}
    pub fn set_f_key(&self,value:crate::wire::WireText){self.0.borrow_mut().f_key=value;}
    pub fn f_owner(&self)->crate::wire::WireText{self.0.borrow().f_owner.clone()}
    pub fn set_f_owner(&self,value:crate::wire::WireText){self.0.borrow_mut().f_owner=value;}
    pub fn f_composition(&self)->crate::public_types::port_api_56c75594055e::T_ImComposition{self.0.borrow().f_composition.clone()}
    pub fn set_f_composition(&self,value:crate::public_types::port_api_56c75594055e::T_ImComposition){self.0.borrow_mut().f_composition=value;}
    pub fn f_bindings(&self)->super::NativeArray<crate::public_types::port_api_56c75594055e::T_ImBinding>{self.0.borrow().f_bindings.clone()}
    pub fn set_f_bindings(&self,value:super::NativeArray<crate::public_types::port_api_56c75594055e::T_ImBinding>){self.0.borrow_mut().f_bindings=value;}
    pub fn f_output(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_output.clone()}
    pub fn set_f_output(&self,value:super::MaybeMissing<crate::wire::WireText>){self.0.borrow_mut().f_output=value;}
    pub fn f_parent(&self)->super::MaybeMissing<crate::brands::port_types_22a48cfd3f08::T_SessionId>{self.0.borrow().f_parent.clone()}
    pub fn set_f_parent(&self,value:super::MaybeMissing<crate::brands::port_types_22a48cfd3f08::T_SessionId>){self.0.borrow_mut().f_parent=value;}
    pub fn f_ephemeral(&self)->super::MaybeMissing<bool>{self.0.borrow().f_ephemeral.clone()}
    pub fn set_f_ephemeral(&self,value:super::MaybeMissing<bool>){self.0.borrow_mut().f_ephemeral=value;}
    pub fn f_meta(&self)->super::MaybeMissing<super::Dictionary<super::Unknown>>{self.0.borrow().f_meta.clone()}
    pub fn set_f_meta(&self,value:super::MaybeMissing<super::Dictionary<super::Unknown>>){self.0.borrow_mut().f_meta=value;}
    pub fn f_sessionId(&self)->crate::brands::port_types_22a48cfd3f08::T_SessionId{self.0.borrow().f_sessionId.clone()}
    pub fn set_f_sessionId(&self,value:crate::brands::port_types_22a48cfd3f08::T_SessionId){self.0.borrow_mut().f_sessionId=value;}
    pub fn f_generation(&self)->f64{self.0.borrow().f_generation.clone()}
    pub fn set_f_generation(&self,value:f64){self.0.borrow_mut().f_generation=value;}
    pub fn f_createdAt(&self)->f64{self.0.borrow().f_createdAt.clone()}
    pub fn set_f_createdAt(&self,value:f64){self.0.borrow_mut().f_createdAt=value;}
    pub fn f_lastActiveAt(&self)->f64{self.0.borrow().f_lastActiveAt.clone()}
    pub fn set_f_lastActiveAt(&self,value:f64){self.0.borrow_mut().f_lastActiveAt=value;}
}

struct B_N_ImStatus_0 {
    identity: std::rc::Rc<()>,
    f_id: crate::wire::WireText,
    f_platform: crate::wire::WireText,
    f_sid: crate::wire::WireText,
    f_status: f64,
}
#[derive(Clone)] pub struct N_ImStatus_0(std::rc::Rc<std::cell::RefCell<B_N_ImStatus_0>>);
impl N_ImStatus_0 {
    pub fn new(f_id: crate::wire::WireText, f_platform: crate::wire::WireText, f_sid: crate::wire::WireText, f_status: f64)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_ImStatus_0{identity: std::rc::Rc::new(()), f_id, f_platform, f_sid, f_status})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_id(&self)->crate::wire::WireText{self.0.borrow().f_id.clone()}
    pub fn set_f_id(&self,value:crate::wire::WireText){self.0.borrow_mut().f_id=value;}
    pub fn f_platform(&self)->crate::wire::WireText{self.0.borrow().f_platform.clone()}
    pub fn set_f_platform(&self,value:crate::wire::WireText){self.0.borrow_mut().f_platform=value;}
    pub fn f_sid(&self)->crate::wire::WireText{self.0.borrow().f_sid.clone()}
    pub fn set_f_sid(&self,value:crate::wire::WireText){self.0.borrow_mut().f_sid=value;}
    pub fn f_status(&self)->f64{self.0.borrow().f_status.clone()}
    pub fn set_f_status(&self,value:f64){self.0.borrow_mut().f_status=value;}
}
pub struct Z_N_ImStatus_0 {
    f_id: crate::wire::WireText,
    f_platform: crate::wire::WireText,
    f_sid: crate::wire::WireText,
    f_status: f64,
}
impl Z_N_ImStatus_0 {
    pub fn new(f_id: crate::wire::WireText, f_platform: crate::wire::WireText, f_sid: crate::wire::WireText, f_status: f64)->Self{Self{f_id, f_platform, f_sid, f_status}}
    pub fn f_id(&self)->&crate::wire::WireText{&self.f_id}
    pub fn f_platform(&self)->&crate::wire::WireText{&self.f_platform}
    pub fn f_sid(&self)->&crate::wire::WireText{&self.f_sid}
    pub fn f_status(&self)->&f64{&self.f_status}
}

struct B_N_ImStatus_1 {
    identity: std::rc::Rc<()>,
    f_key: crate::brands::port_api_56c75594055e::T_ImMessageKey,
    f_outcome: crate::public_types::port_api_56c75594055e::T_ImOutcome,
    f_at: f64,
}
#[derive(Clone)] pub struct N_ImStatus_1(std::rc::Rc<std::cell::RefCell<B_N_ImStatus_1>>);
impl N_ImStatus_1 {
    pub fn new(f_key: crate::brands::port_api_56c75594055e::T_ImMessageKey, f_outcome: crate::public_types::port_api_56c75594055e::T_ImOutcome, f_at: f64)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_ImStatus_1{identity: std::rc::Rc::new(()), f_key, f_outcome, f_at})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_key(&self)->crate::brands::port_api_56c75594055e::T_ImMessageKey{self.0.borrow().f_key.clone()}
    pub fn set_f_key(&self,value:crate::brands::port_api_56c75594055e::T_ImMessageKey){self.0.borrow_mut().f_key=value;}
    pub fn f_outcome(&self)->crate::public_types::port_api_56c75594055e::T_ImOutcome{self.0.borrow().f_outcome.clone()}
    pub fn set_f_outcome(&self,value:crate::public_types::port_api_56c75594055e::T_ImOutcome){self.0.borrow_mut().f_outcome=value;}
    pub fn f_at(&self)->f64{self.0.borrow().f_at.clone()}
    pub fn set_f_at(&self,value:f64){self.0.borrow_mut().f_at=value;}
}
pub struct Z_N_ImStatus_1 {
    f_key: crate::brands::port_api_56c75594055e::T_ImMessageKey,
    f_outcome: crate::public_types::port_api_56c75594055e::R_U_ImOutcome_0,
    f_at: f64,
}
impl Z_N_ImStatus_1 {
    pub fn new(f_key: crate::brands::port_api_56c75594055e::T_ImMessageKey, f_outcome: crate::public_types::port_api_56c75594055e::R_U_ImOutcome_0, f_at: f64)->Self{Self{f_key, f_outcome, f_at}}
    pub fn f_key(&self)->&crate::brands::port_api_56c75594055e::T_ImMessageKey{&self.f_key}
    pub fn f_outcome(&self)->&crate::public_types::port_api_56c75594055e::R_U_ImOutcome_0{&self.f_outcome}
    pub fn f_at(&self)->&f64{&self.f_at}
}

struct D_ImStatus {
    identity: std::rc::Rc<()>,
    f_bots: super::NativeArray<crate::public_types::port_api_56c75594055e::N_ImStatus_0>,
    f_sources: super::NativeArray<crate::public_types::port_api_56c75594055e::T_ImSourceConfig>,
    f_sessions: super::NativeArray<crate::public_types::port_api_56c75594055e::T_ImSessionRecord>,
    f_pendingDeliveries: f64,
    f_pendingMessages: f64,
    f_recent: super::NativeArray<crate::public_types::port_api_56c75594055e::N_ImStatus_1>,
}
#[derive(Clone)] pub struct T_ImStatus(std::rc::Rc<std::cell::RefCell<D_ImStatus>>);
impl T_ImStatus {
    pub fn new(f_bots: super::NativeArray<crate::public_types::port_api_56c75594055e::N_ImStatus_0>, f_sources: super::NativeArray<crate::public_types::port_api_56c75594055e::T_ImSourceConfig>, f_sessions: super::NativeArray<crate::public_types::port_api_56c75594055e::T_ImSessionRecord>, f_pendingDeliveries: f64, f_pendingMessages: f64, f_recent: super::NativeArray<crate::public_types::port_api_56c75594055e::N_ImStatus_1>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ImStatus{identity: std::rc::Rc::new(()), f_bots, f_sources, f_sessions, f_pendingDeliveries, f_pendingMessages, f_recent})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_bots(&self)->super::NativeArray<crate::public_types::port_api_56c75594055e::N_ImStatus_0>{self.0.borrow().f_bots.clone()}
    pub fn set_f_bots(&self,value:super::NativeArray<crate::public_types::port_api_56c75594055e::N_ImStatus_0>){self.0.borrow_mut().f_bots=value;}
    pub fn f_sources(&self)->super::NativeArray<crate::public_types::port_api_56c75594055e::T_ImSourceConfig>{self.0.borrow().f_sources.clone()}
    pub fn set_f_sources(&self,value:super::NativeArray<crate::public_types::port_api_56c75594055e::T_ImSourceConfig>){self.0.borrow_mut().f_sources=value;}
    pub fn f_sessions(&self)->super::NativeArray<crate::public_types::port_api_56c75594055e::T_ImSessionRecord>{self.0.borrow().f_sessions.clone()}
    pub fn set_f_sessions(&self,value:super::NativeArray<crate::public_types::port_api_56c75594055e::T_ImSessionRecord>){self.0.borrow_mut().f_sessions=value;}
    pub fn f_pendingDeliveries(&self)->f64{self.0.borrow().f_pendingDeliveries.clone()}
    pub fn set_f_pendingDeliveries(&self,value:f64){self.0.borrow_mut().f_pendingDeliveries=value;}
    pub fn f_pendingMessages(&self)->f64{self.0.borrow().f_pendingMessages.clone()}
    pub fn set_f_pendingMessages(&self,value:f64){self.0.borrow_mut().f_pendingMessages=value;}
    pub fn f_recent(&self)->super::NativeArray<crate::public_types::port_api_56c75594055e::N_ImStatus_1>{self.0.borrow().f_recent.clone()}
    pub fn set_f_recent(&self,value:super::NativeArray<crate::public_types::port_api_56c75594055e::N_ImStatus_1>){self.0.borrow_mut().f_recent=value;}
}

struct D_ImSourceConfig {
    identity: std::rc::Rc<()>,
    f_id: crate::wire::WireText,
    f_bot: crate::wire::WireText,
    f_chats: super::MaybeMissing<super::NativeArray<crate::wire::WireText>>,
    f_users: super::MaybeMissing<super::NativeArray<crate::wire::WireText>>,
    f_writable: bool,
    f_store: crate::public_types::S_eea00f16c175a2d579a9c825e7ec2f320fc3819c971035c858ae7d331be41d0a,
}
#[derive(Clone)] pub struct T_ImSourceConfig(std::rc::Rc<std::cell::RefCell<D_ImSourceConfig>>);
impl T_ImSourceConfig {
    pub fn new(f_id: crate::wire::WireText, f_bot: crate::wire::WireText, f_chats: super::MaybeMissing<super::NativeArray<crate::wire::WireText>>, f_users: super::MaybeMissing<super::NativeArray<crate::wire::WireText>>, f_writable: bool, f_store: crate::public_types::S_eea00f16c175a2d579a9c825e7ec2f320fc3819c971035c858ae7d331be41d0a)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ImSourceConfig{identity: std::rc::Rc::new(()), f_id, f_bot, f_chats, f_users, f_writable, f_store})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_id(&self)->crate::wire::WireText{self.0.borrow().f_id.clone()}
    pub fn set_f_id(&self,value:crate::wire::WireText){self.0.borrow_mut().f_id=value;}
    pub fn f_bot(&self)->crate::wire::WireText{self.0.borrow().f_bot.clone()}
    pub fn set_f_bot(&self,value:crate::wire::WireText){self.0.borrow_mut().f_bot=value;}
    pub fn f_chats(&self)->super::MaybeMissing<super::NativeArray<crate::wire::WireText>>{self.0.borrow().f_chats.clone()}
    pub fn set_f_chats(&self,value:super::MaybeMissing<super::NativeArray<crate::wire::WireText>>){self.0.borrow_mut().f_chats=value;}
    pub fn f_users(&self)->super::MaybeMissing<super::NativeArray<crate::wire::WireText>>{self.0.borrow().f_users.clone()}
    pub fn set_f_users(&self,value:super::MaybeMissing<super::NativeArray<crate::wire::WireText>>){self.0.borrow_mut().f_users=value;}
    pub fn f_writable(&self)->bool{self.0.borrow().f_writable.clone()}
    pub fn set_f_writable(&self,value:bool){self.0.borrow_mut().f_writable=value;}
    pub fn f_store(&self)->crate::public_types::S_eea00f16c175a2d579a9c825e7ec2f320fc3819c971035c858ae7d331be41d0a{self.0.borrow().f_store.clone()}
    pub fn set_f_store(&self,value:crate::public_types::S_eea00f16c175a2d579a9c825e7ec2f320fc3819c971035c858ae7d331be41d0a){self.0.borrow_mut().f_store=value;}
}
pub struct F_ImSourceConfig {
    f_id: crate::wire::WireText,
    f_bot: crate::wire::WireText,
    f_chats: super::MaybeMissing<super::FrozenArray<crate::wire::WireText>>,
    f_users: super::MaybeMissing<super::FrozenArray<crate::wire::WireText>>,
    f_writable: bool,
    f_store: crate::public_types::S_eea00f16c175a2d579a9c825e7ec2f320fc3819c971035c858ae7d331be41d0a,
}
impl F_ImSourceConfig {
    pub fn new(f_id: crate::wire::WireText, f_bot: crate::wire::WireText, f_chats: super::MaybeMissing<super::FrozenArray<crate::wire::WireText>>, f_users: super::MaybeMissing<super::FrozenArray<crate::wire::WireText>>, f_writable: bool, f_store: crate::public_types::S_eea00f16c175a2d579a9c825e7ec2f320fc3819c971035c858ae7d331be41d0a)->Self{Self{f_id, f_bot, f_chats, f_users, f_writable, f_store}}
    pub fn f_id(&self)->&crate::wire::WireText{&self.f_id}
    pub fn f_bot(&self)->&crate::wire::WireText{&self.f_bot}
    pub fn f_chats(&self)->&super::MaybeMissing<super::FrozenArray<crate::wire::WireText>>{&self.f_chats}
    pub fn f_users(&self)->&super::MaybeMissing<super::FrozenArray<crate::wire::WireText>>{&self.f_users}
    pub fn f_writable(&self)->&bool{&self.f_writable}
    pub fn f_store(&self)->&crate::public_types::S_eea00f16c175a2d579a9c825e7ec2f320fc3819c971035c858ae7d331be41d0a{&self.f_store}
}

struct B_N_ImOutcome_1 {
    identity: std::rc::Rc<()>,
    f_kind: crate::public_types::S_6e7c59316ca95fd437109fb613cd99adf63b94ea43e73c828725c1509a15f468,
    f_by: crate::wire::WireText,
    f_sessions: super::MaybeMissing<super::NativeArray<crate::brands::port_types_22a48cfd3f08::T_SessionId>>,
}
#[derive(Clone)] pub struct N_ImOutcome_1(std::rc::Rc<std::cell::RefCell<B_N_ImOutcome_1>>);
impl N_ImOutcome_1 {
    pub fn new(f_kind: crate::public_types::S_6e7c59316ca95fd437109fb613cd99adf63b94ea43e73c828725c1509a15f468, f_by: crate::wire::WireText, f_sessions: super::MaybeMissing<super::NativeArray<crate::brands::port_types_22a48cfd3f08::T_SessionId>>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_ImOutcome_1{identity: std::rc::Rc::new(()), f_kind, f_by, f_sessions})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_kind(&self)->crate::public_types::S_6e7c59316ca95fd437109fb613cd99adf63b94ea43e73c828725c1509a15f468{self.0.borrow().f_kind.clone()}
    pub fn set_f_kind(&self,value:crate::public_types::S_6e7c59316ca95fd437109fb613cd99adf63b94ea43e73c828725c1509a15f468){self.0.borrow_mut().f_kind=value;}
    pub fn f_by(&self)->crate::wire::WireText{self.0.borrow().f_by.clone()}
    pub fn set_f_by(&self,value:crate::wire::WireText){self.0.borrow_mut().f_by=value;}
    pub fn f_sessions(&self)->super::MaybeMissing<super::NativeArray<crate::brands::port_types_22a48cfd3f08::T_SessionId>>{self.0.borrow().f_sessions.clone()}
    pub fn set_f_sessions(&self,value:super::MaybeMissing<super::NativeArray<crate::brands::port_types_22a48cfd3f08::T_SessionId>>){self.0.borrow_mut().f_sessions=value;}
}
pub struct Z_N_ImOutcome_1 {
    f_kind: crate::public_types::S_6e7c59316ca95fd437109fb613cd99adf63b94ea43e73c828725c1509a15f468,
    f_by: crate::wire::WireText,
    f_sessions: super::MaybeMissing<super::FrozenArray<crate::brands::port_types_22a48cfd3f08::T_SessionId>>,
}
impl Z_N_ImOutcome_1 {
    pub fn new(f_kind: crate::public_types::S_6e7c59316ca95fd437109fb613cd99adf63b94ea43e73c828725c1509a15f468, f_by: crate::wire::WireText, f_sessions: super::MaybeMissing<super::FrozenArray<crate::brands::port_types_22a48cfd3f08::T_SessionId>>)->Self{Self{f_kind, f_by, f_sessions}}
    pub fn f_kind(&self)->&crate::public_types::S_6e7c59316ca95fd437109fb613cd99adf63b94ea43e73c828725c1509a15f468{&self.f_kind}
    pub fn f_by(&self)->&crate::wire::WireText{&self.f_by}
    pub fn f_sessions(&self)->&super::MaybeMissing<super::FrozenArray<crate::brands::port_types_22a48cfd3f08::T_SessionId>>{&self.f_sessions}
}

struct B_N_ImOutcome_2 {
    identity: std::rc::Rc<()>,
    f_kind: crate::public_types::S_8755b0e843aa1374c02ead0481664a3022c5fea15950444ee0aa5c2b27737cce,
    f_reason: super::MaybeMissing<crate::wire::WireText>,
}
#[derive(Clone)] pub struct N_ImOutcome_2(std::rc::Rc<std::cell::RefCell<B_N_ImOutcome_2>>);
impl N_ImOutcome_2 {
    pub fn new(f_kind: crate::public_types::S_8755b0e843aa1374c02ead0481664a3022c5fea15950444ee0aa5c2b27737cce, f_reason: super::MaybeMissing<crate::wire::WireText>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_ImOutcome_2{identity: std::rc::Rc::new(()), f_kind, f_reason})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_kind(&self)->crate::public_types::S_8755b0e843aa1374c02ead0481664a3022c5fea15950444ee0aa5c2b27737cce{self.0.borrow().f_kind.clone()}
    pub fn set_f_kind(&self,value:crate::public_types::S_8755b0e843aa1374c02ead0481664a3022c5fea15950444ee0aa5c2b27737cce){self.0.borrow_mut().f_kind=value;}
    pub fn f_reason(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_reason.clone()}
    pub fn set_f_reason(&self,value:super::MaybeMissing<crate::wire::WireText>){self.0.borrow_mut().f_reason=value;}
}
pub struct Z_N_ImOutcome_2 {
    f_kind: crate::public_types::S_8755b0e843aa1374c02ead0481664a3022c5fea15950444ee0aa5c2b27737cce,
    f_reason: super::MaybeMissing<crate::wire::WireText>,
}
impl Z_N_ImOutcome_2 {
    pub fn new(f_kind: crate::public_types::S_8755b0e843aa1374c02ead0481664a3022c5fea15950444ee0aa5c2b27737cce, f_reason: super::MaybeMissing<crate::wire::WireText>)->Self{Self{f_kind, f_reason}}
    pub fn f_kind(&self)->&crate::public_types::S_8755b0e843aa1374c02ead0481664a3022c5fea15950444ee0aa5c2b27737cce{&self.f_kind}
    pub fn f_reason(&self)->&super::MaybeMissing<crate::wire::WireText>{&self.f_reason}
}

#[derive(Clone)] pub enum U_ImOutcome_0 { V0(crate::public_types::port_api_56c75594055e::N_ImOutcome_1), V1(crate::public_types::port_api_56c75594055e::N_ImOutcome_2) }

pub enum R_U_ImOutcome_0 { V0(super::Snapshot<crate::public_types::port_api_56c75594055e::Z_N_ImOutcome_1>), V1(super::Snapshot<crate::public_types::port_api_56c75594055e::Z_N_ImOutcome_2>) }

pub type T_ImOutcome = crate::public_types::port_api_56c75594055e::U_ImOutcome_0;

