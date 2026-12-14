#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_InstanceSpec {
    identity: std::rc::Rc<()>,
    f_command: crate::wire::WireText,
    f_args: super::ReadonlyArray<crate::wire::WireText>,
    f_cwd: crate::wire::WireText,
    f_env: super::Dictionary<crate::wire::WireText>,
    f_maxMessageBytes: f64,
    f_maxStderrBytes: f64,
    f_killGraceMs: f64,
    f_configuration: super::Unknown,
    f_workspaceUri: crate::wire::WireText,
    f_initializationOptions: super::Unknown,
    f_shutdownTimeoutMs: f64,
}
#[derive(Clone)] pub struct T_InstanceSpec(std::rc::Rc<std::cell::RefCell<D_InstanceSpec>>);
impl T_InstanceSpec {
    pub fn new(f_command: crate::wire::WireText, f_args: super::ReadonlyArray<crate::wire::WireText>, f_cwd: crate::wire::WireText, f_env: super::Dictionary<crate::wire::WireText>, f_maxMessageBytes: f64, f_maxStderrBytes: f64, f_killGraceMs: f64, f_configuration: super::Unknown, f_workspaceUri: crate::wire::WireText, f_initializationOptions: super::Unknown, f_shutdownTimeoutMs: f64)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_InstanceSpec{identity: std::rc::Rc::new(()), f_command, f_args, f_cwd, f_env, f_maxMessageBytes, f_maxStderrBytes, f_killGraceMs, f_configuration, f_workspaceUri, f_initializationOptions, f_shutdownTimeoutMs})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_command(&self)->crate::wire::WireText{self.0.borrow().f_command.clone()}
    pub fn f_args(&self)->super::ReadonlyArray<crate::wire::WireText>{self.0.borrow().f_args.clone()}
    pub fn f_cwd(&self)->crate::wire::WireText{self.0.borrow().f_cwd.clone()}
    pub fn f_env(&self)->super::Dictionary<crate::wire::WireText>{self.0.borrow().f_env.clone()}
    pub fn f_maxMessageBytes(&self)->f64{self.0.borrow().f_maxMessageBytes.clone()}
    pub fn f_maxStderrBytes(&self)->f64{self.0.borrow().f_maxStderrBytes.clone()}
    pub fn f_killGraceMs(&self)->f64{self.0.borrow().f_killGraceMs.clone()}
    pub fn f_configuration(&self)->super::Unknown{self.0.borrow().f_configuration.clone()}
    pub fn f_workspaceUri(&self)->crate::wire::WireText{self.0.borrow().f_workspaceUri.clone()}
    pub fn f_initializationOptions(&self)->super::Unknown{self.0.borrow().f_initializationOptions.clone()}
    pub fn f_shutdownTimeoutMs(&self)->f64{self.0.borrow().f_shutdownTimeoutMs.clone()}
}

