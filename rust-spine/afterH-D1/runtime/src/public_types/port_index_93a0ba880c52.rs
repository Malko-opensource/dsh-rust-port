#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_Config {
    identity: std::rc::Rc<()>,
    f_command: crate::wire::WireText,
    f_args: super::NativeArray<crate::wire::WireText>,
    f_toolCallTimeoutMs: super::MaybeMissing<f64>,
    f_reconnect: crate::public_types::port_connection_dff794c9b25b::T_ReconnectConfig,
}
#[derive(Clone)] pub struct T_Config(std::rc::Rc<std::cell::RefCell<D_Config>>);
impl T_Config {
    pub fn new(f_command: crate::wire::WireText, f_args: super::NativeArray<crate::wire::WireText>, f_toolCallTimeoutMs: super::MaybeMissing<f64>, f_reconnect: crate::public_types::port_connection_dff794c9b25b::T_ReconnectConfig)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_Config{identity: std::rc::Rc::new(()), f_command, f_args, f_toolCallTimeoutMs, f_reconnect})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_command(&self)->crate::wire::WireText{self.0.borrow().f_command.clone()}
    pub fn set_f_command(&self,value:crate::wire::WireText){self.0.borrow_mut().f_command=value;}
    pub fn f_args(&self)->super::NativeArray<crate::wire::WireText>{self.0.borrow().f_args.clone()}
    pub fn set_f_args(&self,value:super::NativeArray<crate::wire::WireText>){self.0.borrow_mut().f_args=value;}
    pub fn f_toolCallTimeoutMs(&self)->super::MaybeMissing<f64>{self.0.borrow().f_toolCallTimeoutMs.clone()}
    pub fn set_f_toolCallTimeoutMs(&self,value:super::MaybeMissing<f64>){self.0.borrow_mut().f_toolCallTimeoutMs=value;}
    pub fn f_reconnect(&self)->crate::public_types::port_connection_dff794c9b25b::T_ReconnectConfig{self.0.borrow().f_reconnect.clone()}
    pub fn set_f_reconnect(&self,value:crate::public_types::port_connection_dff794c9b25b::T_ReconnectConfig){self.0.borrow_mut().f_reconnect=value;}
}
pub struct F_Config {
    f_command: crate::wire::WireText,
    f_args: super::FrozenArray<crate::wire::WireText>,
    f_toolCallTimeoutMs: super::MaybeMissing<f64>,
    f_reconnect: super::Snapshot<crate::public_types::port_connection_dff794c9b25b::F_ReconnectConfig>,
}
impl F_Config {
    pub fn new(f_command: crate::wire::WireText, f_args: super::FrozenArray<crate::wire::WireText>, f_toolCallTimeoutMs: super::MaybeMissing<f64>, f_reconnect: super::Snapshot<crate::public_types::port_connection_dff794c9b25b::F_ReconnectConfig>)->Self{Self{f_command, f_args, f_toolCallTimeoutMs, f_reconnect}}
    pub fn f_command(&self)->&crate::wire::WireText{&self.f_command}
    pub fn f_args(&self)->&super::FrozenArray<crate::wire::WireText>{&self.f_args}
    pub fn f_toolCallTimeoutMs(&self)->&super::MaybeMissing<f64>{&self.f_toolCallTimeoutMs}
    pub fn f_reconnect(&self)->&super::Snapshot<crate::public_types::port_connection_dff794c9b25b::F_ReconnectConfig>{&self.f_reconnect}
}

