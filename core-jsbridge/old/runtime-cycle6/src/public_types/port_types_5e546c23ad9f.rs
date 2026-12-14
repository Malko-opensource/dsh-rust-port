#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct B_N_McpManagedServerStatus_1 {
    identity: std::rc::Rc<()>,
    f_state: crate::public_types::S_b576622fe8bfb3890fb538fe1eb9ac6050c3f6ed2407d239873f80d6acbe073d,
    f_result: crate::public_types::port_types_7a84ca127ed7::T_McpCloseResult,
}
#[derive(Clone)] pub struct N_McpManagedServerStatus_1(std::rc::Rc<std::cell::RefCell<B_N_McpManagedServerStatus_1>>);
impl N_McpManagedServerStatus_1 {
    pub fn new(f_state: crate::public_types::S_b576622fe8bfb3890fb538fe1eb9ac6050c3f6ed2407d239873f80d6acbe073d, f_result: crate::public_types::port_types_7a84ca127ed7::T_McpCloseResult)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_McpManagedServerStatus_1{identity: std::rc::Rc::new(()), f_state, f_result})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_state(&self)->crate::public_types::S_b576622fe8bfb3890fb538fe1eb9ac6050c3f6ed2407d239873f80d6acbe073d{self.0.borrow().f_state.clone()}
    pub fn set_f_state(&self,value:crate::public_types::S_b576622fe8bfb3890fb538fe1eb9ac6050c3f6ed2407d239873f80d6acbe073d){self.0.borrow_mut().f_state=value;}
    pub fn f_result(&self)->crate::public_types::port_types_7a84ca127ed7::T_McpCloseResult{self.0.borrow().f_result.clone()}
    pub fn set_f_result(&self,value:crate::public_types::port_types_7a84ca127ed7::T_McpCloseResult){self.0.borrow_mut().f_result=value;}
}
pub struct Z_N_McpManagedServerStatus_1 {
    f_state: crate::public_types::S_b576622fe8bfb3890fb538fe1eb9ac6050c3f6ed2407d239873f80d6acbe073d,
    f_result: super::Snapshot<crate::public_types::port_types_7a84ca127ed7::F_McpCloseResult>,
}
impl Z_N_McpManagedServerStatus_1 {
    pub fn new(f_state: crate::public_types::S_b576622fe8bfb3890fb538fe1eb9ac6050c3f6ed2407d239873f80d6acbe073d, f_result: super::Snapshot<crate::public_types::port_types_7a84ca127ed7::F_McpCloseResult>)->Self{Self{f_state, f_result}}
    pub fn f_state(&self)->&crate::public_types::S_b576622fe8bfb3890fb538fe1eb9ac6050c3f6ed2407d239873f80d6acbe073d{&self.f_state}
    pub fn f_result(&self)->&super::Snapshot<crate::public_types::port_types_7a84ca127ed7::F_McpCloseResult>{&self.f_result}
}

struct B_N_McpManagedServerStatus_2 {
    identity: std::rc::Rc<()>,
    f_state: crate::public_types::S_0c2661614ad6a5d49ced80affab5b823669fbdde336cbf8423fb20cc6f038693,
    f_lastError: crate::wire::WireText,
}
#[derive(Clone)] pub struct N_McpManagedServerStatus_2(std::rc::Rc<std::cell::RefCell<B_N_McpManagedServerStatus_2>>);
impl N_McpManagedServerStatus_2 {
    pub fn new(f_state: crate::public_types::S_0c2661614ad6a5d49ced80affab5b823669fbdde336cbf8423fb20cc6f038693, f_lastError: crate::wire::WireText)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_McpManagedServerStatus_2{identity: std::rc::Rc::new(()), f_state, f_lastError})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_state(&self)->crate::public_types::S_0c2661614ad6a5d49ced80affab5b823669fbdde336cbf8423fb20cc6f038693{self.0.borrow().f_state.clone()}
    pub fn set_f_state(&self,value:crate::public_types::S_0c2661614ad6a5d49ced80affab5b823669fbdde336cbf8423fb20cc6f038693){self.0.borrow_mut().f_state=value;}
    pub fn f_lastError(&self)->crate::wire::WireText{self.0.borrow().f_lastError.clone()}
    pub fn set_f_lastError(&self,value:crate::wire::WireText){self.0.borrow_mut().f_lastError=value;}
}
pub struct Z_N_McpManagedServerStatus_2 {
    f_state: crate::public_types::S_0c2661614ad6a5d49ced80affab5b823669fbdde336cbf8423fb20cc6f038693,
    f_lastError: crate::wire::WireText,
}
impl Z_N_McpManagedServerStatus_2 {
    pub fn new(f_state: crate::public_types::S_0c2661614ad6a5d49ced80affab5b823669fbdde336cbf8423fb20cc6f038693, f_lastError: crate::wire::WireText)->Self{Self{f_state, f_lastError}}
    pub fn f_state(&self)->&crate::public_types::S_0c2661614ad6a5d49ced80affab5b823669fbdde336cbf8423fb20cc6f038693{&self.f_state}
    pub fn f_lastError(&self)->&crate::wire::WireText{&self.f_lastError}
}

struct B_N_McpManagedServerStatus_3 {
    identity: std::rc::Rc<()>,
    f_state: crate::public_types::S_b2c41c1da87ddee3b4f48ca6b2902f861d40e5635054c61a9e2d1b7a709625aa,
    f_reason: crate::contracts::port_types_7a84ca127ed7::T_McpAuthorizationReason,
    f_lastError: crate::wire::WireText,
}
#[derive(Clone)] pub struct N_McpManagedServerStatus_3(std::rc::Rc<std::cell::RefCell<B_N_McpManagedServerStatus_3>>);
impl N_McpManagedServerStatus_3 {
    pub fn new(f_state: crate::public_types::S_b2c41c1da87ddee3b4f48ca6b2902f861d40e5635054c61a9e2d1b7a709625aa, f_reason: crate::contracts::port_types_7a84ca127ed7::T_McpAuthorizationReason, f_lastError: crate::wire::WireText)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_McpManagedServerStatus_3{identity: std::rc::Rc::new(()), f_state, f_reason, f_lastError})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_state(&self)->crate::public_types::S_b2c41c1da87ddee3b4f48ca6b2902f861d40e5635054c61a9e2d1b7a709625aa{self.0.borrow().f_state.clone()}
    pub fn set_f_state(&self,value:crate::public_types::S_b2c41c1da87ddee3b4f48ca6b2902f861d40e5635054c61a9e2d1b7a709625aa){self.0.borrow_mut().f_state=value;}
    pub fn f_reason(&self)->crate::contracts::port_types_7a84ca127ed7::T_McpAuthorizationReason{self.0.borrow().f_reason.clone()}
    pub fn set_f_reason(&self,value:crate::contracts::port_types_7a84ca127ed7::T_McpAuthorizationReason){self.0.borrow_mut().f_reason=value;}
    pub fn f_lastError(&self)->crate::wire::WireText{self.0.borrow().f_lastError.clone()}
    pub fn set_f_lastError(&self,value:crate::wire::WireText){self.0.borrow_mut().f_lastError=value;}
}
pub struct Z_N_McpManagedServerStatus_3 {
    f_state: crate::public_types::S_b2c41c1da87ddee3b4f48ca6b2902f861d40e5635054c61a9e2d1b7a709625aa,
    f_reason: crate::contracts::port_types_7a84ca127ed7::T_McpAuthorizationReason,
    f_lastError: crate::wire::WireText,
}
impl Z_N_McpManagedServerStatus_3 {
    pub fn new(f_state: crate::public_types::S_b2c41c1da87ddee3b4f48ca6b2902f861d40e5635054c61a9e2d1b7a709625aa, f_reason: crate::contracts::port_types_7a84ca127ed7::T_McpAuthorizationReason, f_lastError: crate::wire::WireText)->Self{Self{f_state, f_reason, f_lastError}}
    pub fn f_state(&self)->&crate::public_types::S_b2c41c1da87ddee3b4f48ca6b2902f861d40e5635054c61a9e2d1b7a709625aa{&self.f_state}
    pub fn f_reason(&self)->&crate::contracts::port_types_7a84ca127ed7::T_McpAuthorizationReason{&self.f_reason}
    pub fn f_lastError(&self)->&crate::wire::WireText{&self.f_lastError}
}

struct B_N_McpManagedServerStatus_4 {
    identity: std::rc::Rc<()>,
    f_state: crate::public_types::S_ff131dd11a28e7603a4e17be475c3d8cdb9ced3d0b2421f6344393c3aaf471bc,
    f_attempt: f64,
}
#[derive(Clone)] pub struct N_McpManagedServerStatus_4(std::rc::Rc<std::cell::RefCell<B_N_McpManagedServerStatus_4>>);
impl N_McpManagedServerStatus_4 {
    pub fn new(f_state: crate::public_types::S_ff131dd11a28e7603a4e17be475c3d8cdb9ced3d0b2421f6344393c3aaf471bc, f_attempt: f64)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_McpManagedServerStatus_4{identity: std::rc::Rc::new(()), f_state, f_attempt})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_state(&self)->crate::public_types::S_ff131dd11a28e7603a4e17be475c3d8cdb9ced3d0b2421f6344393c3aaf471bc{self.0.borrow().f_state.clone()}
    pub fn set_f_state(&self,value:crate::public_types::S_ff131dd11a28e7603a4e17be475c3d8cdb9ced3d0b2421f6344393c3aaf471bc){self.0.borrow_mut().f_state=value;}
    pub fn f_attempt(&self)->f64{self.0.borrow().f_attempt.clone()}
    pub fn set_f_attempt(&self,value:f64){self.0.borrow_mut().f_attempt=value;}
}
pub struct Z_N_McpManagedServerStatus_4 {
    f_state: crate::public_types::S_ff131dd11a28e7603a4e17be475c3d8cdb9ced3d0b2421f6344393c3aaf471bc,
    f_attempt: f64,
}
impl Z_N_McpManagedServerStatus_4 {
    pub fn new(f_state: crate::public_types::S_ff131dd11a28e7603a4e17be475c3d8cdb9ced3d0b2421f6344393c3aaf471bc, f_attempt: f64)->Self{Self{f_state, f_attempt}}
    pub fn f_state(&self)->&crate::public_types::S_ff131dd11a28e7603a4e17be475c3d8cdb9ced3d0b2421f6344393c3aaf471bc{&self.f_state}
    pub fn f_attempt(&self)->&f64{&self.f_attempt}
}

struct B_N_McpManagedServerStatus_5 {
    identity: std::rc::Rc<()>,
    f_state: crate::public_types::S_d6e918027411c79829b57c11da84f94ee73503710f782ed88d15a3b2e34ee251,
    f_toolCount: f64,
    f_connectedAt: f64,
}
#[derive(Clone)] pub struct N_McpManagedServerStatus_5(std::rc::Rc<std::cell::RefCell<B_N_McpManagedServerStatus_5>>);
impl N_McpManagedServerStatus_5 {
    pub fn new(f_state: crate::public_types::S_d6e918027411c79829b57c11da84f94ee73503710f782ed88d15a3b2e34ee251, f_toolCount: f64, f_connectedAt: f64)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_McpManagedServerStatus_5{identity: std::rc::Rc::new(()), f_state, f_toolCount, f_connectedAt})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_state(&self)->crate::public_types::S_d6e918027411c79829b57c11da84f94ee73503710f782ed88d15a3b2e34ee251{self.0.borrow().f_state.clone()}
    pub fn set_f_state(&self,value:crate::public_types::S_d6e918027411c79829b57c11da84f94ee73503710f782ed88d15a3b2e34ee251){self.0.borrow_mut().f_state=value;}
    pub fn f_toolCount(&self)->f64{self.0.borrow().f_toolCount.clone()}
    pub fn set_f_toolCount(&self,value:f64){self.0.borrow_mut().f_toolCount=value;}
    pub fn f_connectedAt(&self)->f64{self.0.borrow().f_connectedAt.clone()}
    pub fn set_f_connectedAt(&self,value:f64){self.0.borrow_mut().f_connectedAt=value;}
}
pub struct Z_N_McpManagedServerStatus_5 {
    f_state: crate::public_types::S_d6e918027411c79829b57c11da84f94ee73503710f782ed88d15a3b2e34ee251,
    f_toolCount: f64,
    f_connectedAt: f64,
}
impl Z_N_McpManagedServerStatus_5 {
    pub fn new(f_state: crate::public_types::S_d6e918027411c79829b57c11da84f94ee73503710f782ed88d15a3b2e34ee251, f_toolCount: f64, f_connectedAt: f64)->Self{Self{f_state, f_toolCount, f_connectedAt}}
    pub fn f_state(&self)->&crate::public_types::S_d6e918027411c79829b57c11da84f94ee73503710f782ed88d15a3b2e34ee251{&self.f_state}
    pub fn f_toolCount(&self)->&f64{&self.f_toolCount}
    pub fn f_connectedAt(&self)->&f64{&self.f_connectedAt}
}

struct B_N_McpManagedServerStatus_6 {
    identity: std::rc::Rc<()>,
    f_state: crate::public_types::S_fee157a31faf7952c85c12e0c046d262146911483d994fa9630d7133f70a6b0f,
    f_attempt: f64,
    f_maxAttempts: f64,
    f_nextRetryAtMs: f64,
    f_lastError: crate::wire::WireText,
}
#[derive(Clone)] pub struct N_McpManagedServerStatus_6(std::rc::Rc<std::cell::RefCell<B_N_McpManagedServerStatus_6>>);
impl N_McpManagedServerStatus_6 {
    pub fn new(f_state: crate::public_types::S_fee157a31faf7952c85c12e0c046d262146911483d994fa9630d7133f70a6b0f, f_attempt: f64, f_maxAttempts: f64, f_nextRetryAtMs: f64, f_lastError: crate::wire::WireText)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_McpManagedServerStatus_6{identity: std::rc::Rc::new(()), f_state, f_attempt, f_maxAttempts, f_nextRetryAtMs, f_lastError})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_state(&self)->crate::public_types::S_fee157a31faf7952c85c12e0c046d262146911483d994fa9630d7133f70a6b0f{self.0.borrow().f_state.clone()}
    pub fn set_f_state(&self,value:crate::public_types::S_fee157a31faf7952c85c12e0c046d262146911483d994fa9630d7133f70a6b0f){self.0.borrow_mut().f_state=value;}
    pub fn f_attempt(&self)->f64{self.0.borrow().f_attempt.clone()}
    pub fn set_f_attempt(&self,value:f64){self.0.borrow_mut().f_attempt=value;}
    pub fn f_maxAttempts(&self)->f64{self.0.borrow().f_maxAttempts.clone()}
    pub fn set_f_maxAttempts(&self,value:f64){self.0.borrow_mut().f_maxAttempts=value;}
    pub fn f_nextRetryAtMs(&self)->f64{self.0.borrow().f_nextRetryAtMs.clone()}
    pub fn set_f_nextRetryAtMs(&self,value:f64){self.0.borrow_mut().f_nextRetryAtMs=value;}
    pub fn f_lastError(&self)->crate::wire::WireText{self.0.borrow().f_lastError.clone()}
    pub fn set_f_lastError(&self,value:crate::wire::WireText){self.0.borrow_mut().f_lastError=value;}
}
pub struct Z_N_McpManagedServerStatus_6 {
    f_state: crate::public_types::S_fee157a31faf7952c85c12e0c046d262146911483d994fa9630d7133f70a6b0f,
    f_attempt: f64,
    f_maxAttempts: f64,
    f_nextRetryAtMs: f64,
    f_lastError: crate::wire::WireText,
}
impl Z_N_McpManagedServerStatus_6 {
    pub fn new(f_state: crate::public_types::S_fee157a31faf7952c85c12e0c046d262146911483d994fa9630d7133f70a6b0f, f_attempt: f64, f_maxAttempts: f64, f_nextRetryAtMs: f64, f_lastError: crate::wire::WireText)->Self{Self{f_state, f_attempt, f_maxAttempts, f_nextRetryAtMs, f_lastError}}
    pub fn f_state(&self)->&crate::public_types::S_fee157a31faf7952c85c12e0c046d262146911483d994fa9630d7133f70a6b0f{&self.f_state}
    pub fn f_attempt(&self)->&f64{&self.f_attempt}
    pub fn f_maxAttempts(&self)->&f64{&self.f_maxAttempts}
    pub fn f_nextRetryAtMs(&self)->&f64{&self.f_nextRetryAtMs}
    pub fn f_lastError(&self)->&crate::wire::WireText{&self.f_lastError}
}

struct B_N_McpManagedServerStatus_7 {
    identity: std::rc::Rc<()>,
    f_state: crate::public_types::S_fa424aa176746c93182ce5e4f75d367a2af1adfcf1edfab7f8bf38a538fa43ad,
    f_reason: crate::public_types::S_127525194534f003e679fef7d33e828b3d4e1a57489a7d9b96b4560264e1d0a2,
    f_lastError: super::MaybeMissing<crate::wire::WireText>,
}
#[derive(Clone)] pub struct N_McpManagedServerStatus_7(std::rc::Rc<std::cell::RefCell<B_N_McpManagedServerStatus_7>>);
impl N_McpManagedServerStatus_7 {
    pub fn new(f_state: crate::public_types::S_fa424aa176746c93182ce5e4f75d367a2af1adfcf1edfab7f8bf38a538fa43ad, f_reason: crate::public_types::S_127525194534f003e679fef7d33e828b3d4e1a57489a7d9b96b4560264e1d0a2, f_lastError: super::MaybeMissing<crate::wire::WireText>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_McpManagedServerStatus_7{identity: std::rc::Rc::new(()), f_state, f_reason, f_lastError})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_state(&self)->crate::public_types::S_fa424aa176746c93182ce5e4f75d367a2af1adfcf1edfab7f8bf38a538fa43ad{self.0.borrow().f_state.clone()}
    pub fn set_f_state(&self,value:crate::public_types::S_fa424aa176746c93182ce5e4f75d367a2af1adfcf1edfab7f8bf38a538fa43ad){self.0.borrow_mut().f_state=value;}
    pub fn f_reason(&self)->crate::public_types::S_127525194534f003e679fef7d33e828b3d4e1a57489a7d9b96b4560264e1d0a2{self.0.borrow().f_reason.clone()}
    pub fn set_f_reason(&self,value:crate::public_types::S_127525194534f003e679fef7d33e828b3d4e1a57489a7d9b96b4560264e1d0a2){self.0.borrow_mut().f_reason=value;}
    pub fn f_lastError(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_lastError.clone()}
    pub fn set_f_lastError(&self,value:super::MaybeMissing<crate::wire::WireText>){self.0.borrow_mut().f_lastError=value;}
}
pub struct Z_N_McpManagedServerStatus_7 {
    f_state: crate::public_types::S_fa424aa176746c93182ce5e4f75d367a2af1adfcf1edfab7f8bf38a538fa43ad,
    f_reason: crate::public_types::S_127525194534f003e679fef7d33e828b3d4e1a57489a7d9b96b4560264e1d0a2,
    f_lastError: super::MaybeMissing<crate::wire::WireText>,
}
impl Z_N_McpManagedServerStatus_7 {
    pub fn new(f_state: crate::public_types::S_fa424aa176746c93182ce5e4f75d367a2af1adfcf1edfab7f8bf38a538fa43ad, f_reason: crate::public_types::S_127525194534f003e679fef7d33e828b3d4e1a57489a7d9b96b4560264e1d0a2, f_lastError: super::MaybeMissing<crate::wire::WireText>)->Self{Self{f_state, f_reason, f_lastError}}
    pub fn f_state(&self)->&crate::public_types::S_fa424aa176746c93182ce5e4f75d367a2af1adfcf1edfab7f8bf38a538fa43ad{&self.f_state}
    pub fn f_reason(&self)->&crate::public_types::S_127525194534f003e679fef7d33e828b3d4e1a57489a7d9b96b4560264e1d0a2{&self.f_reason}
    pub fn f_lastError(&self)->&super::MaybeMissing<crate::wire::WireText>{&self.f_lastError}
}

struct B_N_McpManagedServerStatus_8 {
    identity: std::rc::Rc<()>,
    f_state: crate::public_types::S_9982c77107fc84c3a01ffcc418fc63bcfc463fc1806f5642ef9ef912679d5773,
}
#[derive(Clone)] pub struct N_McpManagedServerStatus_8(std::rc::Rc<std::cell::RefCell<B_N_McpManagedServerStatus_8>>);
impl N_McpManagedServerStatus_8 {
    pub fn new(f_state: crate::public_types::S_9982c77107fc84c3a01ffcc418fc63bcfc463fc1806f5642ef9ef912679d5773)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_McpManagedServerStatus_8{identity: std::rc::Rc::new(()), f_state})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_state(&self)->crate::public_types::S_9982c77107fc84c3a01ffcc418fc63bcfc463fc1806f5642ef9ef912679d5773{self.0.borrow().f_state.clone()}
    pub fn set_f_state(&self,value:crate::public_types::S_9982c77107fc84c3a01ffcc418fc63bcfc463fc1806f5642ef9ef912679d5773){self.0.borrow_mut().f_state=value;}
}
pub struct Z_N_McpManagedServerStatus_8 {
    f_state: crate::public_types::S_9982c77107fc84c3a01ffcc418fc63bcfc463fc1806f5642ef9ef912679d5773,
}
impl Z_N_McpManagedServerStatus_8 {
    pub fn new(f_state: crate::public_types::S_9982c77107fc84c3a01ffcc418fc63bcfc463fc1806f5642ef9ef912679d5773)->Self{Self{f_state}}
    pub fn f_state(&self)->&crate::public_types::S_9982c77107fc84c3a01ffcc418fc63bcfc463fc1806f5642ef9ef912679d5773{&self.f_state}
}

struct B_N_McpManagedServerStatus_9 {
    identity: std::rc::Rc<()>,
    f_state: crate::public_types::S_fa424aa176746c93182ce5e4f75d367a2af1adfcf1edfab7f8bf38a538fa43ad,
    f_reason: crate::public_types::S_daf07c749f08d32fa8da120a9bd98a93bcd9df2df8fd11b9e3caa916ec87a0e8,
    f_lastError: crate::wire::WireText,
}
#[derive(Clone)] pub struct N_McpManagedServerStatus_9(std::rc::Rc<std::cell::RefCell<B_N_McpManagedServerStatus_9>>);
impl N_McpManagedServerStatus_9 {
    pub fn new(f_state: crate::public_types::S_fa424aa176746c93182ce5e4f75d367a2af1adfcf1edfab7f8bf38a538fa43ad, f_reason: crate::public_types::S_daf07c749f08d32fa8da120a9bd98a93bcd9df2df8fd11b9e3caa916ec87a0e8, f_lastError: crate::wire::WireText)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_McpManagedServerStatus_9{identity: std::rc::Rc::new(()), f_state, f_reason, f_lastError})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_state(&self)->crate::public_types::S_fa424aa176746c93182ce5e4f75d367a2af1adfcf1edfab7f8bf38a538fa43ad{self.0.borrow().f_state.clone()}
    pub fn set_f_state(&self,value:crate::public_types::S_fa424aa176746c93182ce5e4f75d367a2af1adfcf1edfab7f8bf38a538fa43ad){self.0.borrow_mut().f_state=value;}
    pub fn f_reason(&self)->crate::public_types::S_daf07c749f08d32fa8da120a9bd98a93bcd9df2df8fd11b9e3caa916ec87a0e8{self.0.borrow().f_reason.clone()}
    pub fn set_f_reason(&self,value:crate::public_types::S_daf07c749f08d32fa8da120a9bd98a93bcd9df2df8fd11b9e3caa916ec87a0e8){self.0.borrow_mut().f_reason=value;}
    pub fn f_lastError(&self)->crate::wire::WireText{self.0.borrow().f_lastError.clone()}
    pub fn set_f_lastError(&self,value:crate::wire::WireText){self.0.borrow_mut().f_lastError=value;}
}
pub struct Z_N_McpManagedServerStatus_9 {
    f_state: crate::public_types::S_fa424aa176746c93182ce5e4f75d367a2af1adfcf1edfab7f8bf38a538fa43ad,
    f_reason: crate::public_types::S_daf07c749f08d32fa8da120a9bd98a93bcd9df2df8fd11b9e3caa916ec87a0e8,
    f_lastError: crate::wire::WireText,
}
impl Z_N_McpManagedServerStatus_9 {
    pub fn new(f_state: crate::public_types::S_fa424aa176746c93182ce5e4f75d367a2af1adfcf1edfab7f8bf38a538fa43ad, f_reason: crate::public_types::S_daf07c749f08d32fa8da120a9bd98a93bcd9df2df8fd11b9e3caa916ec87a0e8, f_lastError: crate::wire::WireText)->Self{Self{f_state, f_reason, f_lastError}}
    pub fn f_state(&self)->&crate::public_types::S_fa424aa176746c93182ce5e4f75d367a2af1adfcf1edfab7f8bf38a538fa43ad{&self.f_state}
    pub fn f_reason(&self)->&crate::public_types::S_daf07c749f08d32fa8da120a9bd98a93bcd9df2df8fd11b9e3caa916ec87a0e8{&self.f_reason}
    pub fn f_lastError(&self)->&crate::wire::WireText{&self.f_lastError}
}

struct B_N_McpManagedServerStatus_10 {
    identity: std::rc::Rc<()>,
    f_state: crate::public_types::S_fa424aa176746c93182ce5e4f75d367a2af1adfcf1edfab7f8bf38a538fa43ad,
    f_reason: crate::public_types::S_cbc677b23f5d6a2f1b9299cb25e24024eb853281f72a94d2249e621f86498dbc,
    f_result: crate::public_types::port_types_7a84ca127ed7::T_McpCloseResult,
}
#[derive(Clone)] pub struct N_McpManagedServerStatus_10(std::rc::Rc<std::cell::RefCell<B_N_McpManagedServerStatus_10>>);
impl N_McpManagedServerStatus_10 {
    pub fn new(f_state: crate::public_types::S_fa424aa176746c93182ce5e4f75d367a2af1adfcf1edfab7f8bf38a538fa43ad, f_reason: crate::public_types::S_cbc677b23f5d6a2f1b9299cb25e24024eb853281f72a94d2249e621f86498dbc, f_result: crate::public_types::port_types_7a84ca127ed7::T_McpCloseResult)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_McpManagedServerStatus_10{identity: std::rc::Rc::new(()), f_state, f_reason, f_result})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_state(&self)->crate::public_types::S_fa424aa176746c93182ce5e4f75d367a2af1adfcf1edfab7f8bf38a538fa43ad{self.0.borrow().f_state.clone()}
    pub fn set_f_state(&self,value:crate::public_types::S_fa424aa176746c93182ce5e4f75d367a2af1adfcf1edfab7f8bf38a538fa43ad){self.0.borrow_mut().f_state=value;}
    pub fn f_reason(&self)->crate::public_types::S_cbc677b23f5d6a2f1b9299cb25e24024eb853281f72a94d2249e621f86498dbc{self.0.borrow().f_reason.clone()}
    pub fn set_f_reason(&self,value:crate::public_types::S_cbc677b23f5d6a2f1b9299cb25e24024eb853281f72a94d2249e621f86498dbc){self.0.borrow_mut().f_reason=value;}
    pub fn f_result(&self)->crate::public_types::port_types_7a84ca127ed7::T_McpCloseResult{self.0.borrow().f_result.clone()}
    pub fn set_f_result(&self,value:crate::public_types::port_types_7a84ca127ed7::T_McpCloseResult){self.0.borrow_mut().f_result=value;}
}
pub struct Z_N_McpManagedServerStatus_10 {
    f_state: crate::public_types::S_fa424aa176746c93182ce5e4f75d367a2af1adfcf1edfab7f8bf38a538fa43ad,
    f_reason: crate::public_types::S_cbc677b23f5d6a2f1b9299cb25e24024eb853281f72a94d2249e621f86498dbc,
    f_result: super::Snapshot<crate::public_types::port_types_7a84ca127ed7::F_McpCloseResult>,
}
impl Z_N_McpManagedServerStatus_10 {
    pub fn new(f_state: crate::public_types::S_fa424aa176746c93182ce5e4f75d367a2af1adfcf1edfab7f8bf38a538fa43ad, f_reason: crate::public_types::S_cbc677b23f5d6a2f1b9299cb25e24024eb853281f72a94d2249e621f86498dbc, f_result: super::Snapshot<crate::public_types::port_types_7a84ca127ed7::F_McpCloseResult>)->Self{Self{f_state, f_reason, f_result}}
    pub fn f_state(&self)->&crate::public_types::S_fa424aa176746c93182ce5e4f75d367a2af1adfcf1edfab7f8bf38a538fa43ad{&self.f_state}
    pub fn f_reason(&self)->&crate::public_types::S_cbc677b23f5d6a2f1b9299cb25e24024eb853281f72a94d2249e621f86498dbc{&self.f_reason}
    pub fn f_result(&self)->&super::Snapshot<crate::public_types::port_types_7a84ca127ed7::F_McpCloseResult>{&self.f_result}
}

#[derive(Clone)] pub enum U_McpManagedServerStatus_0 { V0(crate::public_types::port_types_5e546c23ad9f::N_McpManagedServerStatus_1), V1(crate::public_types::port_types_5e546c23ad9f::N_McpManagedServerStatus_2), V2(crate::public_types::port_types_5e546c23ad9f::N_McpManagedServerStatus_3), V3(crate::public_types::port_types_5e546c23ad9f::N_McpManagedServerStatus_4), V4(crate::public_types::port_types_5e546c23ad9f::N_McpManagedServerStatus_5), V5(crate::public_types::port_types_5e546c23ad9f::N_McpManagedServerStatus_6), V6(crate::public_types::port_types_5e546c23ad9f::N_McpManagedServerStatus_7), V7(crate::public_types::port_types_5e546c23ad9f::N_McpManagedServerStatus_8), V8(crate::public_types::port_types_5e546c23ad9f::N_McpManagedServerStatus_9), V9(crate::public_types::port_types_5e546c23ad9f::N_McpManagedServerStatus_10) }

pub enum R_U_McpManagedServerStatus_0 { V0(super::Snapshot<crate::public_types::port_types_5e546c23ad9f::Z_N_McpManagedServerStatus_1>), V1(super::Snapshot<crate::public_types::port_types_5e546c23ad9f::Z_N_McpManagedServerStatus_2>), V2(super::Snapshot<crate::public_types::port_types_5e546c23ad9f::Z_N_McpManagedServerStatus_3>), V3(super::Snapshot<crate::public_types::port_types_5e546c23ad9f::Z_N_McpManagedServerStatus_4>), V4(super::Snapshot<crate::public_types::port_types_5e546c23ad9f::Z_N_McpManagedServerStatus_5>), V5(super::Snapshot<crate::public_types::port_types_5e546c23ad9f::Z_N_McpManagedServerStatus_6>), V6(super::Snapshot<crate::public_types::port_types_5e546c23ad9f::Z_N_McpManagedServerStatus_7>), V7(super::Snapshot<crate::public_types::port_types_5e546c23ad9f::Z_N_McpManagedServerStatus_8>), V8(super::Snapshot<crate::public_types::port_types_5e546c23ad9f::Z_N_McpManagedServerStatus_9>), V9(super::Snapshot<crate::public_types::port_types_5e546c23ad9f::Z_N_McpManagedServerStatus_10>) }

pub type T_McpManagedServerStatus = crate::public_types::port_types_5e546c23ad9f::U_McpManagedServerStatus_0;

struct D_McpManagedServerView {
    identity: std::rc::Rc<()>,
    f_authorization: super::MaybeMissing<crate::public_types::port_types_7a84ca127ed7::T_McpOAuthAttemptView>,
    f_name: crate::wire::WireText,
    f_configured: bool,
    f_status: crate::public_types::port_types_5e546c23ad9f::T_McpManagedServerStatus,
}
#[derive(Clone)] pub struct T_McpManagedServerView(std::rc::Rc<std::cell::RefCell<D_McpManagedServerView>>);
impl T_McpManagedServerView {
    pub fn new(f_authorization: super::MaybeMissing<crate::public_types::port_types_7a84ca127ed7::T_McpOAuthAttemptView>, f_name: crate::wire::WireText, f_configured: bool, f_status: crate::public_types::port_types_5e546c23ad9f::T_McpManagedServerStatus)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_McpManagedServerView{identity: std::rc::Rc::new(()), f_authorization, f_name, f_configured, f_status})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_authorization(&self)->super::MaybeMissing<crate::public_types::port_types_7a84ca127ed7::T_McpOAuthAttemptView>{self.0.borrow().f_authorization.clone()}
    pub fn set_f_authorization(&self,value:super::MaybeMissing<crate::public_types::port_types_7a84ca127ed7::T_McpOAuthAttemptView>){self.0.borrow_mut().f_authorization=value;}
    pub fn f_name(&self)->crate::wire::WireText{self.0.borrow().f_name.clone()}
    pub fn set_f_name(&self,value:crate::wire::WireText){self.0.borrow_mut().f_name=value;}
    pub fn f_configured(&self)->bool{self.0.borrow().f_configured.clone()}
    pub fn set_f_configured(&self,value:bool){self.0.borrow_mut().f_configured=value;}
    pub fn f_status(&self)->crate::public_types::port_types_5e546c23ad9f::T_McpManagedServerStatus{self.0.borrow().f_status.clone()}
    pub fn set_f_status(&self,value:crate::public_types::port_types_5e546c23ad9f::T_McpManagedServerStatus){self.0.borrow_mut().f_status=value;}
}
pub struct F_McpManagedServerView {
    f_authorization: super::MaybeMissing<super::Snapshot<crate::public_types::port_types_7a84ca127ed7::F_McpOAuthAttemptView>>,
    f_name: crate::wire::WireText,
    f_configured: bool,
    f_status: crate::public_types::port_types_5e546c23ad9f::R_U_McpManagedServerStatus_0,
}
impl F_McpManagedServerView {
    pub fn new(f_authorization: super::MaybeMissing<super::Snapshot<crate::public_types::port_types_7a84ca127ed7::F_McpOAuthAttemptView>>, f_name: crate::wire::WireText, f_configured: bool, f_status: crate::public_types::port_types_5e546c23ad9f::R_U_McpManagedServerStatus_0)->Self{Self{f_authorization, f_name, f_configured, f_status}}
    pub fn f_authorization(&self)->&super::MaybeMissing<super::Snapshot<crate::public_types::port_types_7a84ca127ed7::F_McpOAuthAttemptView>>{&self.f_authorization}
    pub fn f_name(&self)->&crate::wire::WireText{&self.f_name}
    pub fn f_configured(&self)->&bool{&self.f_configured}
    pub fn f_status(&self)->&crate::public_types::port_types_5e546c23ad9f::R_U_McpManagedServerStatus_0{&self.f_status}
}

