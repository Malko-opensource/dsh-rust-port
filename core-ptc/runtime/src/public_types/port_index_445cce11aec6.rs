#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_SandboxExecutionPolicy {
    identity: std::rc::Rc<()>,
    f_mode: crate::contracts::port_index_445cce11aec6::T_SandboxMode,
    f_workspaceRoot: crate::wire::WireText,
    f_additionalWritableRoots: super::MaybeMissing<super::ReadonlyArray<crate::wire::WireText>>,
    f_sessionId: super::MaybeMissing<crate::brands::port_types_22a48cfd3f08::T_SessionId>,
}
#[derive(Clone)] pub struct T_SandboxExecutionPolicy(std::rc::Rc<std::cell::RefCell<D_SandboxExecutionPolicy>>);
impl T_SandboxExecutionPolicy {
    pub fn new(f_mode: crate::contracts::port_index_445cce11aec6::T_SandboxMode, f_workspaceRoot: crate::wire::WireText, f_additionalWritableRoots: super::MaybeMissing<super::ReadonlyArray<crate::wire::WireText>>, f_sessionId: super::MaybeMissing<crate::brands::port_types_22a48cfd3f08::T_SessionId>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_SandboxExecutionPolicy{identity: std::rc::Rc::new(()), f_mode, f_workspaceRoot, f_additionalWritableRoots, f_sessionId})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_mode(&self)->crate::contracts::port_index_445cce11aec6::T_SandboxMode{self.0.borrow().f_mode.clone()}
    pub fn set_f_mode(&self,value:crate::contracts::port_index_445cce11aec6::T_SandboxMode){self.0.borrow_mut().f_mode=value;}
    pub fn f_workspaceRoot(&self)->crate::wire::WireText{self.0.borrow().f_workspaceRoot.clone()}
    pub fn set_f_workspaceRoot(&self,value:crate::wire::WireText){self.0.borrow_mut().f_workspaceRoot=value;}
    pub fn f_additionalWritableRoots(&self)->super::MaybeMissing<super::ReadonlyArray<crate::wire::WireText>>{self.0.borrow().f_additionalWritableRoots.clone()}
    pub fn set_f_additionalWritableRoots(&self,value:super::MaybeMissing<super::ReadonlyArray<crate::wire::WireText>>){self.0.borrow_mut().f_additionalWritableRoots=value;}
    pub fn f_sessionId(&self)->super::MaybeMissing<crate::brands::port_types_22a48cfd3f08::T_SessionId>{self.0.borrow().f_sessionId.clone()}
    pub fn set_f_sessionId(&self,value:super::MaybeMissing<crate::brands::port_types_22a48cfd3f08::T_SessionId>){self.0.borrow_mut().f_sessionId=value;}
}
pub struct F_SandboxExecutionPolicy {
    f_mode: crate::contracts::port_index_445cce11aec6::T_SandboxMode,
    f_workspaceRoot: crate::wire::WireText,
    f_additionalWritableRoots: super::MaybeMissing<super::FrozenArray<crate::wire::WireText>>,
    f_sessionId: super::MaybeMissing<crate::brands::port_types_22a48cfd3f08::T_SessionId>,
}
impl F_SandboxExecutionPolicy {
    pub fn new(f_mode: crate::contracts::port_index_445cce11aec6::T_SandboxMode, f_workspaceRoot: crate::wire::WireText, f_additionalWritableRoots: super::MaybeMissing<super::FrozenArray<crate::wire::WireText>>, f_sessionId: super::MaybeMissing<crate::brands::port_types_22a48cfd3f08::T_SessionId>)->Self{Self{f_mode, f_workspaceRoot, f_additionalWritableRoots, f_sessionId}}
    pub fn f_mode(&self)->&crate::contracts::port_index_445cce11aec6::T_SandboxMode{&self.f_mode}
    pub fn f_workspaceRoot(&self)->&crate::wire::WireText{&self.f_workspaceRoot}
    pub fn f_additionalWritableRoots(&self)->&super::MaybeMissing<super::FrozenArray<crate::wire::WireText>>{&self.f_additionalWritableRoots}
    pub fn f_sessionId(&self)->&super::MaybeMissing<crate::brands::port_types_22a48cfd3f08::T_SessionId>{&self.f_sessionId}
}

