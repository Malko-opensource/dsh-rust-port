#![allow(non_snake_case,non_camel_case_types,dead_code)]

#[derive(Clone)] pub enum U_WireProviderCapability_0 { V0(bool), V1(super::Dictionary<super::Unknown>) }

pub type T_WireProviderCapability = super::MaybeUndefined<crate::public_types::port_protocol_eb2969ac2300::U_WireProviderCapability_0>;

#[derive(Clone)] pub enum U_WireServerCapabilities_0 { V0(super::LiteralNumber<0x0000000000000000>), V1(super::LiteralNumber<0x3ff0000000000000>), V2(super::LiteralNumber<0x4000000000000000>), V3(crate::public_types::port_protocol_eb2969ac2300::T_WireTextDocumentSyncOptions) }

pub enum R_U_WireServerCapabilities_0 { V0(super::LiteralNumber<0x0000000000000000>), V1(super::LiteralNumber<0x3ff0000000000000>), V2(super::LiteralNumber<0x4000000000000000>), V3(super::Snapshot<crate::public_types::port_protocol_eb2969ac2300::F_WireTextDocumentSyncOptions>) }

struct D_WireServerCapabilities {
    identity: std::rc::Rc<()>,
    f_positionEncoding: super::MaybeMissing<crate::wire::WireText>,
    f_textDocumentSync: super::MaybeMissing<crate::public_types::port_protocol_eb2969ac2300::U_WireServerCapabilities_0>,
    f_definitionProvider: super::MaybeMissing<crate::public_types::port_protocol_eb2969ac2300::T_WireProviderCapability>,
    f_referencesProvider: super::MaybeMissing<crate::public_types::port_protocol_eb2969ac2300::T_WireProviderCapability>,
    f_implementationProvider: super::MaybeMissing<crate::public_types::port_protocol_eb2969ac2300::T_WireProviderCapability>,
    f_hoverProvider: super::MaybeMissing<crate::public_types::port_protocol_eb2969ac2300::T_WireProviderCapability>,
}
#[derive(Clone)] pub struct T_WireServerCapabilities(std::rc::Rc<std::cell::RefCell<D_WireServerCapabilities>>);
impl T_WireServerCapabilities {
    pub fn new(f_positionEncoding: super::MaybeMissing<crate::wire::WireText>, f_textDocumentSync: super::MaybeMissing<crate::public_types::port_protocol_eb2969ac2300::U_WireServerCapabilities_0>, f_definitionProvider: super::MaybeMissing<crate::public_types::port_protocol_eb2969ac2300::T_WireProviderCapability>, f_referencesProvider: super::MaybeMissing<crate::public_types::port_protocol_eb2969ac2300::T_WireProviderCapability>, f_implementationProvider: super::MaybeMissing<crate::public_types::port_protocol_eb2969ac2300::T_WireProviderCapability>, f_hoverProvider: super::MaybeMissing<crate::public_types::port_protocol_eb2969ac2300::T_WireProviderCapability>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_WireServerCapabilities{identity: std::rc::Rc::new(()), f_positionEncoding, f_textDocumentSync, f_definitionProvider, f_referencesProvider, f_implementationProvider, f_hoverProvider})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_positionEncoding(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_positionEncoding.clone()}
    pub fn f_textDocumentSync(&self)->super::MaybeMissing<crate::public_types::port_protocol_eb2969ac2300::U_WireServerCapabilities_0>{self.0.borrow().f_textDocumentSync.clone()}
    pub fn f_definitionProvider(&self)->super::MaybeMissing<crate::public_types::port_protocol_eb2969ac2300::T_WireProviderCapability>{self.0.borrow().f_definitionProvider.clone()}
    pub fn f_referencesProvider(&self)->super::MaybeMissing<crate::public_types::port_protocol_eb2969ac2300::T_WireProviderCapability>{self.0.borrow().f_referencesProvider.clone()}
    pub fn f_implementationProvider(&self)->super::MaybeMissing<crate::public_types::port_protocol_eb2969ac2300::T_WireProviderCapability>{self.0.borrow().f_implementationProvider.clone()}
    pub fn f_hoverProvider(&self)->super::MaybeMissing<crate::public_types::port_protocol_eb2969ac2300::T_WireProviderCapability>{self.0.borrow().f_hoverProvider.clone()}
}

struct D_WireTextDocumentSyncOptions {
    identity: std::rc::Rc<()>,
    f_openClose: super::MaybeMissing<bool>,
    f_change: super::MaybeMissing<crate::public_types::port_protocol_eb2969ac2300::T_WireTextDocumentSyncKind>,
}
#[derive(Clone)] pub struct T_WireTextDocumentSyncOptions(std::rc::Rc<std::cell::RefCell<D_WireTextDocumentSyncOptions>>);
impl T_WireTextDocumentSyncOptions {
    pub fn new(f_openClose: super::MaybeMissing<bool>, f_change: super::MaybeMissing<crate::public_types::port_protocol_eb2969ac2300::T_WireTextDocumentSyncKind>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_WireTextDocumentSyncOptions{identity: std::rc::Rc::new(()), f_openClose, f_change})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_openClose(&self)->super::MaybeMissing<bool>{self.0.borrow().f_openClose.clone()}
    pub fn f_change(&self)->super::MaybeMissing<crate::public_types::port_protocol_eb2969ac2300::T_WireTextDocumentSyncKind>{self.0.borrow().f_change.clone()}
}
pub struct F_WireTextDocumentSyncOptions {
    f_openClose: super::MaybeMissing<bool>,
    f_change: super::MaybeMissing<crate::public_types::port_protocol_eb2969ac2300::R_U_WireTextDocumentSyncKind_0>,
}
impl F_WireTextDocumentSyncOptions {
    pub fn new(f_openClose: super::MaybeMissing<bool>, f_change: super::MaybeMissing<crate::public_types::port_protocol_eb2969ac2300::R_U_WireTextDocumentSyncKind_0>)->Self{Self{f_openClose, f_change}}
    pub fn f_openClose(&self)->&super::MaybeMissing<bool>{&self.f_openClose}
    pub fn f_change(&self)->&super::MaybeMissing<crate::public_types::port_protocol_eb2969ac2300::R_U_WireTextDocumentSyncKind_0>{&self.f_change}
}

#[derive(Clone)] pub enum U_WireTextDocumentSyncKind_0 { V0(super::LiteralNumber<0x0000000000000000>), V1(super::LiteralNumber<0x3ff0000000000000>), V2(super::LiteralNumber<0x4000000000000000>) }

pub enum R_U_WireTextDocumentSyncKind_0 { V0(super::LiteralNumber<0x0000000000000000>), V1(super::LiteralNumber<0x3ff0000000000000>), V2(super::LiteralNumber<0x4000000000000000>) }

pub type T_WireTextDocumentSyncKind = crate::public_types::port_protocol_eb2969ac2300::U_WireTextDocumentSyncKind_0;

