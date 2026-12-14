#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_LspLocalServerConfig {
    identity: std::rc::Rc<()>,
    f_command: crate::wire::WireText,
    f_extensionToLanguage: super::Dictionary<crate::wire::WireText>,
    f_args: super::MaybeMissing<super::NativeArray<crate::wire::WireText>>,
    f_env: super::MaybeMissing<super::Dictionary<crate::wire::WireText>>,
    f_initializationOptions: super::MaybeMissing<super::Unknown>,
    f_configuration: super::MaybeMissing<super::Unknown>,
    f_maxMessageBytes: super::MaybeMissing<f64>,
    f_maxStderrBytes: super::MaybeMissing<f64>,
    f_maxDocumentBytes: super::MaybeMissing<f64>,
    f_shutdownTimeoutMs: super::MaybeMissing<f64>,
    f_killGraceMs: super::MaybeMissing<f64>,
}
#[derive(Clone)] pub struct T_LspLocalServerConfig(std::rc::Rc<std::cell::RefCell<D_LspLocalServerConfig>>);
impl T_LspLocalServerConfig {
    pub fn new(f_command: crate::wire::WireText, f_extensionToLanguage: super::Dictionary<crate::wire::WireText>, f_args: super::MaybeMissing<super::NativeArray<crate::wire::WireText>>, f_env: super::MaybeMissing<super::Dictionary<crate::wire::WireText>>, f_initializationOptions: super::MaybeMissing<super::Unknown>, f_configuration: super::MaybeMissing<super::Unknown>, f_maxMessageBytes: super::MaybeMissing<f64>, f_maxStderrBytes: super::MaybeMissing<f64>, f_maxDocumentBytes: super::MaybeMissing<f64>, f_shutdownTimeoutMs: super::MaybeMissing<f64>, f_killGraceMs: super::MaybeMissing<f64>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_LspLocalServerConfig{identity: std::rc::Rc::new(()), f_command, f_extensionToLanguage, f_args, f_env, f_initializationOptions, f_configuration, f_maxMessageBytes, f_maxStderrBytes, f_maxDocumentBytes, f_shutdownTimeoutMs, f_killGraceMs})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_command(&self)->crate::wire::WireText{self.0.borrow().f_command.clone()}
    pub fn set_f_command(&self,value:crate::wire::WireText){self.0.borrow_mut().f_command=value;}
    pub fn f_extensionToLanguage(&self)->super::Dictionary<crate::wire::WireText>{self.0.borrow().f_extensionToLanguage.clone()}
    pub fn set_f_extensionToLanguage(&self,value:super::Dictionary<crate::wire::WireText>){self.0.borrow_mut().f_extensionToLanguage=value;}
    pub fn f_args(&self)->super::MaybeMissing<super::NativeArray<crate::wire::WireText>>{self.0.borrow().f_args.clone()}
    pub fn set_f_args(&self,value:super::MaybeMissing<super::NativeArray<crate::wire::WireText>>){self.0.borrow_mut().f_args=value;}
    pub fn f_env(&self)->super::MaybeMissing<super::Dictionary<crate::wire::WireText>>{self.0.borrow().f_env.clone()}
    pub fn set_f_env(&self,value:super::MaybeMissing<super::Dictionary<crate::wire::WireText>>){self.0.borrow_mut().f_env=value;}
    pub fn f_initializationOptions(&self)->super::MaybeMissing<super::Unknown>{self.0.borrow().f_initializationOptions.clone()}
    pub fn set_f_initializationOptions(&self,value:super::MaybeMissing<super::Unknown>){self.0.borrow_mut().f_initializationOptions=value;}
    pub fn f_configuration(&self)->super::MaybeMissing<super::Unknown>{self.0.borrow().f_configuration.clone()}
    pub fn set_f_configuration(&self,value:super::MaybeMissing<super::Unknown>){self.0.borrow_mut().f_configuration=value;}
    pub fn f_maxMessageBytes(&self)->super::MaybeMissing<f64>{self.0.borrow().f_maxMessageBytes.clone()}
    pub fn set_f_maxMessageBytes(&self,value:super::MaybeMissing<f64>){self.0.borrow_mut().f_maxMessageBytes=value;}
    pub fn f_maxStderrBytes(&self)->super::MaybeMissing<f64>{self.0.borrow().f_maxStderrBytes.clone()}
    pub fn set_f_maxStderrBytes(&self,value:super::MaybeMissing<f64>){self.0.borrow_mut().f_maxStderrBytes=value;}
    pub fn f_maxDocumentBytes(&self)->super::MaybeMissing<f64>{self.0.borrow().f_maxDocumentBytes.clone()}
    pub fn set_f_maxDocumentBytes(&self,value:super::MaybeMissing<f64>){self.0.borrow_mut().f_maxDocumentBytes=value;}
    pub fn f_shutdownTimeoutMs(&self)->super::MaybeMissing<f64>{self.0.borrow().f_shutdownTimeoutMs.clone()}
    pub fn set_f_shutdownTimeoutMs(&self,value:super::MaybeMissing<f64>){self.0.borrow_mut().f_shutdownTimeoutMs=value;}
    pub fn f_killGraceMs(&self)->super::MaybeMissing<f64>{self.0.borrow().f_killGraceMs.clone()}
    pub fn set_f_killGraceMs(&self,value:super::MaybeMissing<f64>){self.0.borrow_mut().f_killGraceMs=value;}
}

struct D_Config {
    identity: std::rc::Rc<()>,
    f_servers: super::Dictionary<crate::public_types::port_index_615f4f000313::T_LspLocalServerConfig>,
}
#[derive(Clone)] pub struct T_Config(std::rc::Rc<std::cell::RefCell<D_Config>>);
impl T_Config {
    pub fn new(f_servers: super::Dictionary<crate::public_types::port_index_615f4f000313::T_LspLocalServerConfig>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_Config{identity: std::rc::Rc::new(()), f_servers})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_servers(&self)->super::Dictionary<crate::public_types::port_index_615f4f000313::T_LspLocalServerConfig>{self.0.borrow().f_servers.clone()}
    pub fn set_f_servers(&self,value:super::Dictionary<crate::public_types::port_index_615f4f000313::T_LspLocalServerConfig>){self.0.borrow_mut().f_servers=value;}
}

