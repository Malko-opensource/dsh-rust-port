#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_PanelTerminalPolicy {
    identity: std::rc::Rc<()>,
    f_launched: crate::public_types::port_index_445cce11aec6::T_SandboxExecutionPolicy,
    f_current: super::NativeCallable<super::Unknown, (), Vec<super::Unknown>, crate::public_types::port_index_445cce11aec6::T_SandboxExecutionPolicy>,
}
#[derive(Clone)] pub struct T_PanelTerminalPolicy(std::rc::Rc<std::cell::RefCell<D_PanelTerminalPolicy>>);
impl T_PanelTerminalPolicy {
    pub fn new(f_launched: crate::public_types::port_index_445cce11aec6::T_SandboxExecutionPolicy, f_current: super::NativeCallable<super::Unknown, (), Vec<super::Unknown>, crate::public_types::port_index_445cce11aec6::T_SandboxExecutionPolicy>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_PanelTerminalPolicy{identity: std::rc::Rc::new(()), f_launched, f_current})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_launched(&self)->crate::public_types::port_index_445cce11aec6::T_SandboxExecutionPolicy{self.0.borrow().f_launched.clone()}
    pub fn f_current(&self)->super::NativeCallable<super::Unknown, (), Vec<super::Unknown>, crate::public_types::port_index_445cce11aec6::T_SandboxExecutionPolicy>{self.0.borrow().f_current.clone()}
}

