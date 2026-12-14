#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_DesktopRelease {
    identity: std::rc::Rc<()>,
    f_schemaVersion: super::LiteralNumber<0x3ff0000000000000>,
    f_version: crate::wire::WireText,
    f_hostProtocolVersion: super::LiteralNumber<0x4014000000000000>,
    f_nodeVersion: crate::wire::WireText,
    f_pnpmVersion: crate::wire::WireText,
}
#[derive(Clone)] pub struct T_DesktopRelease(std::rc::Rc<std::cell::RefCell<D_DesktopRelease>>);
impl T_DesktopRelease {
    pub fn new(f_schemaVersion: super::LiteralNumber<0x3ff0000000000000>, f_version: crate::wire::WireText, f_hostProtocolVersion: super::LiteralNumber<0x4014000000000000>, f_nodeVersion: crate::wire::WireText, f_pnpmVersion: crate::wire::WireText)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_DesktopRelease{identity: std::rc::Rc::new(()), f_schemaVersion, f_version, f_hostProtocolVersion, f_nodeVersion, f_pnpmVersion})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_schemaVersion(&self)->super::LiteralNumber<0x3ff0000000000000>{self.0.borrow().f_schemaVersion.clone()}
    pub fn f_version(&self)->crate::wire::WireText{self.0.borrow().f_version.clone()}
    pub fn f_hostProtocolVersion(&self)->super::LiteralNumber<0x4014000000000000>{self.0.borrow().f_hostProtocolVersion.clone()}
    pub fn f_nodeVersion(&self)->crate::wire::WireText{self.0.borrow().f_nodeVersion.clone()}
    pub fn f_pnpmVersion(&self)->crate::wire::WireText{self.0.borrow().f_pnpmVersion.clone()}
}
pub struct F_DesktopRelease {
    f_schemaVersion: super::LiteralNumber<0x3ff0000000000000>,
    f_version: crate::wire::WireText,
    f_hostProtocolVersion: super::LiteralNumber<0x4014000000000000>,
    f_nodeVersion: crate::wire::WireText,
    f_pnpmVersion: crate::wire::WireText,
}
impl F_DesktopRelease {
    pub fn new(f_schemaVersion: super::LiteralNumber<0x3ff0000000000000>, f_version: crate::wire::WireText, f_hostProtocolVersion: super::LiteralNumber<0x4014000000000000>, f_nodeVersion: crate::wire::WireText, f_pnpmVersion: crate::wire::WireText)->Self{Self{f_schemaVersion, f_version, f_hostProtocolVersion, f_nodeVersion, f_pnpmVersion}}
    pub fn f_schemaVersion(&self)->&super::LiteralNumber<0x3ff0000000000000>{&self.f_schemaVersion}
    pub fn f_version(&self)->&crate::wire::WireText{&self.f_version}
    pub fn f_hostProtocolVersion(&self)->&super::LiteralNumber<0x4014000000000000>{&self.f_hostProtocolVersion}
    pub fn f_nodeVersion(&self)->&crate::wire::WireText{&self.f_nodeVersion}
    pub fn f_pnpmVersion(&self)->&crate::wire::WireText{&self.f_pnpmVersion}
}

