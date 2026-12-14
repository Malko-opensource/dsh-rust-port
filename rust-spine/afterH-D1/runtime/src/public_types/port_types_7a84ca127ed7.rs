#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_McpCloseResult {
    identity: std::rc::Rc<()>,
    f_closeConfirmed: bool,
    f_cleanupError: super::MaybeMissing<crate::wire::WireText>,
}
#[derive(Clone)] pub struct T_McpCloseResult(std::rc::Rc<std::cell::RefCell<D_McpCloseResult>>);
impl T_McpCloseResult {
    pub fn new(f_closeConfirmed: bool, f_cleanupError: super::MaybeMissing<crate::wire::WireText>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_McpCloseResult{identity: std::rc::Rc::new(()), f_closeConfirmed, f_cleanupError})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_closeConfirmed(&self)->bool{self.0.borrow().f_closeConfirmed.clone()}
    pub fn set_f_closeConfirmed(&self,value:bool){self.0.borrow_mut().f_closeConfirmed=value;}
    pub fn f_cleanupError(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_cleanupError.clone()}
    pub fn set_f_cleanupError(&self,value:super::MaybeMissing<crate::wire::WireText>){self.0.borrow_mut().f_cleanupError=value;}
}
pub struct F_McpCloseResult {
    f_closeConfirmed: bool,
    f_cleanupError: super::MaybeMissing<crate::wire::WireText>,
}
impl F_McpCloseResult {
    pub fn new(f_closeConfirmed: bool, f_cleanupError: super::MaybeMissing<crate::wire::WireText>)->Self{Self{f_closeConfirmed, f_cleanupError}}
    pub fn f_closeConfirmed(&self)->&bool{&self.f_closeConfirmed}
    pub fn f_cleanupError(&self)->&super::MaybeMissing<crate::wire::WireText>{&self.f_cleanupError}
}

struct D_McpOAuthAttemptView {
    identity: std::rc::Rc<()>,
    f_id: crate::brands::port_types_7a84ca127ed7::T_McpOAuthAttemptId,
    f_phase: crate::public_types::S_01595815d6d6376c3ac71fce6d62ae9af0edbe588694f9eee07cf38d6f27fa30,
    f_authorizationUrl: super::MaybeMissing<crate::wire::WireText>,
    f_lastError: super::MaybeMissing<crate::wire::WireText>,
}
#[derive(Clone)] pub struct T_McpOAuthAttemptView(std::rc::Rc<std::cell::RefCell<D_McpOAuthAttemptView>>);
impl T_McpOAuthAttemptView {
    pub fn new(f_id: crate::brands::port_types_7a84ca127ed7::T_McpOAuthAttemptId, f_phase: crate::public_types::S_01595815d6d6376c3ac71fce6d62ae9af0edbe588694f9eee07cf38d6f27fa30, f_authorizationUrl: super::MaybeMissing<crate::wire::WireText>, f_lastError: super::MaybeMissing<crate::wire::WireText>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_McpOAuthAttemptView{identity: std::rc::Rc::new(()), f_id, f_phase, f_authorizationUrl, f_lastError})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_id(&self)->crate::brands::port_types_7a84ca127ed7::T_McpOAuthAttemptId{self.0.borrow().f_id.clone()}
    pub fn set_f_id(&self,value:crate::brands::port_types_7a84ca127ed7::T_McpOAuthAttemptId){self.0.borrow_mut().f_id=value;}
    pub fn f_phase(&self)->crate::public_types::S_01595815d6d6376c3ac71fce6d62ae9af0edbe588694f9eee07cf38d6f27fa30{self.0.borrow().f_phase.clone()}
    pub fn set_f_phase(&self,value:crate::public_types::S_01595815d6d6376c3ac71fce6d62ae9af0edbe588694f9eee07cf38d6f27fa30){self.0.borrow_mut().f_phase=value;}
    pub fn f_authorizationUrl(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_authorizationUrl.clone()}
    pub fn set_f_authorizationUrl(&self,value:super::MaybeMissing<crate::wire::WireText>){self.0.borrow_mut().f_authorizationUrl=value;}
    pub fn f_lastError(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_lastError.clone()}
    pub fn set_f_lastError(&self,value:super::MaybeMissing<crate::wire::WireText>){self.0.borrow_mut().f_lastError=value;}
}
pub struct F_McpOAuthAttemptView {
    f_id: crate::brands::port_types_7a84ca127ed7::T_McpOAuthAttemptId,
    f_phase: crate::public_types::S_01595815d6d6376c3ac71fce6d62ae9af0edbe588694f9eee07cf38d6f27fa30,
    f_authorizationUrl: super::MaybeMissing<crate::wire::WireText>,
    f_lastError: super::MaybeMissing<crate::wire::WireText>,
}
impl F_McpOAuthAttemptView {
    pub fn new(f_id: crate::brands::port_types_7a84ca127ed7::T_McpOAuthAttemptId, f_phase: crate::public_types::S_01595815d6d6376c3ac71fce6d62ae9af0edbe588694f9eee07cf38d6f27fa30, f_authorizationUrl: super::MaybeMissing<crate::wire::WireText>, f_lastError: super::MaybeMissing<crate::wire::WireText>)->Self{Self{f_id, f_phase, f_authorizationUrl, f_lastError}}
    pub fn f_id(&self)->&crate::brands::port_types_7a84ca127ed7::T_McpOAuthAttemptId{&self.f_id}
    pub fn f_phase(&self)->&crate::public_types::S_01595815d6d6376c3ac71fce6d62ae9af0edbe588694f9eee07cf38d6f27fa30{&self.f_phase}
    pub fn f_authorizationUrl(&self)->&super::MaybeMissing<crate::wire::WireText>{&self.f_authorizationUrl}
    pub fn f_lastError(&self)->&super::MaybeMissing<crate::wire::WireText>{&self.f_lastError}
}

