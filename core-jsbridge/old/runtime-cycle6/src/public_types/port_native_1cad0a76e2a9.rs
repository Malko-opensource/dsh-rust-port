#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct B_N_DesktopShortcutInput_1 {
    identity: std::rc::Rc<()>,
    f_revision: crate::public_types::port_persistence_9bd9be942821::T_ShortcutRevision,
    f_kind: crate::public_types::S_b223f5263a81d3c1b4b41e5736429a4dc9b7f8da550befd6c109e6614359233b,
    f_commandId: crate::public_types::port_binding_803ba471b648::T_ShortcutCommandId,
}
#[derive(Clone)] pub struct N_DesktopShortcutInput_1(std::rc::Rc<std::cell::RefCell<B_N_DesktopShortcutInput_1>>);
impl N_DesktopShortcutInput_1 {
    pub fn new(f_revision: crate::public_types::port_persistence_9bd9be942821::T_ShortcutRevision, f_kind: crate::public_types::S_b223f5263a81d3c1b4b41e5736429a4dc9b7f8da550befd6c109e6614359233b, f_commandId: crate::public_types::port_binding_803ba471b648::T_ShortcutCommandId)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_DesktopShortcutInput_1{identity: std::rc::Rc::new(()), f_revision, f_kind, f_commandId})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_revision(&self)->crate::public_types::port_persistence_9bd9be942821::T_ShortcutRevision{self.0.borrow().f_revision.clone()}
    pub fn f_kind(&self)->crate::public_types::S_b223f5263a81d3c1b4b41e5736429a4dc9b7f8da550befd6c109e6614359233b{self.0.borrow().f_kind.clone()}
    pub fn f_commandId(&self)->crate::public_types::port_binding_803ba471b648::T_ShortcutCommandId{self.0.borrow().f_commandId.clone()}
}
pub struct Z_N_DesktopShortcutInput_1 {
    f_revision: crate::public_types::port_persistence_9bd9be942821::T_ShortcutRevision,
    f_kind: crate::public_types::S_b223f5263a81d3c1b4b41e5736429a4dc9b7f8da550befd6c109e6614359233b,
    f_commandId: crate::public_types::port_binding_803ba471b648::T_ShortcutCommandId,
}
impl Z_N_DesktopShortcutInput_1 {
    pub fn new(f_revision: crate::public_types::port_persistence_9bd9be942821::T_ShortcutRevision, f_kind: crate::public_types::S_b223f5263a81d3c1b4b41e5736429a4dc9b7f8da550befd6c109e6614359233b, f_commandId: crate::public_types::port_binding_803ba471b648::T_ShortcutCommandId)->Self{Self{f_revision, f_kind, f_commandId}}
    pub fn f_revision(&self)->&crate::public_types::port_persistence_9bd9be942821::T_ShortcutRevision{&self.f_revision}
    pub fn f_kind(&self)->&crate::public_types::S_b223f5263a81d3c1b4b41e5736429a4dc9b7f8da550befd6c109e6614359233b{&self.f_kind}
    pub fn f_commandId(&self)->&crate::public_types::port_binding_803ba471b648::T_ShortcutCommandId{&self.f_commandId}
}

struct B_N_DesktopShortcutInput_2 {
    identity: std::rc::Rc<()>,
    f_revision: crate::public_types::port_persistence_9bd9be942821::T_ShortcutRevision,
    f_kind: crate::public_types::S_5c280682393d05a86bc89cdf9daec118e424eeadfb6a4b2668335c979d0e84c3,
    f_frameName: crate::wire::WireText,
    f_code: crate::wire::WireText,
    f_secondCode: super::MaybeMissing<crate::wire::WireText>,
    f_control: bool,
    f_alt: bool,
    f_shift: bool,
    f_meta: bool,
    f_repeat: bool,
}
#[derive(Clone)] pub struct N_DesktopShortcutInput_2(std::rc::Rc<std::cell::RefCell<B_N_DesktopShortcutInput_2>>);
impl N_DesktopShortcutInput_2 {
    pub fn new(f_revision: crate::public_types::port_persistence_9bd9be942821::T_ShortcutRevision, f_kind: crate::public_types::S_5c280682393d05a86bc89cdf9daec118e424eeadfb6a4b2668335c979d0e84c3, f_frameName: crate::wire::WireText, f_code: crate::wire::WireText, f_secondCode: super::MaybeMissing<crate::wire::WireText>, f_control: bool, f_alt: bool, f_shift: bool, f_meta: bool, f_repeat: bool)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_DesktopShortcutInput_2{identity: std::rc::Rc::new(()), f_revision, f_kind, f_frameName, f_code, f_secondCode, f_control, f_alt, f_shift, f_meta, f_repeat})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_revision(&self)->crate::public_types::port_persistence_9bd9be942821::T_ShortcutRevision{self.0.borrow().f_revision.clone()}
    pub fn f_kind(&self)->crate::public_types::S_5c280682393d05a86bc89cdf9daec118e424eeadfb6a4b2668335c979d0e84c3{self.0.borrow().f_kind.clone()}
    pub fn f_frameName(&self)->crate::wire::WireText{self.0.borrow().f_frameName.clone()}
    pub fn f_code(&self)->crate::wire::WireText{self.0.borrow().f_code.clone()}
    pub fn f_secondCode(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_secondCode.clone()}
    pub fn f_control(&self)->bool{self.0.borrow().f_control.clone()}
    pub fn f_alt(&self)->bool{self.0.borrow().f_alt.clone()}
    pub fn f_shift(&self)->bool{self.0.borrow().f_shift.clone()}
    pub fn f_meta(&self)->bool{self.0.borrow().f_meta.clone()}
    pub fn f_repeat(&self)->bool{self.0.borrow().f_repeat.clone()}
}
pub struct Z_N_DesktopShortcutInput_2 {
    f_revision: crate::public_types::port_persistence_9bd9be942821::T_ShortcutRevision,
    f_kind: crate::public_types::S_5c280682393d05a86bc89cdf9daec118e424eeadfb6a4b2668335c979d0e84c3,
    f_frameName: crate::wire::WireText,
    f_code: crate::wire::WireText,
    f_secondCode: super::MaybeMissing<crate::wire::WireText>,
    f_control: bool,
    f_alt: bool,
    f_shift: bool,
    f_meta: bool,
    f_repeat: bool,
}
impl Z_N_DesktopShortcutInput_2 {
    pub fn new(f_revision: crate::public_types::port_persistence_9bd9be942821::T_ShortcutRevision, f_kind: crate::public_types::S_5c280682393d05a86bc89cdf9daec118e424eeadfb6a4b2668335c979d0e84c3, f_frameName: crate::wire::WireText, f_code: crate::wire::WireText, f_secondCode: super::MaybeMissing<crate::wire::WireText>, f_control: bool, f_alt: bool, f_shift: bool, f_meta: bool, f_repeat: bool)->Self{Self{f_revision, f_kind, f_frameName, f_code, f_secondCode, f_control, f_alt, f_shift, f_meta, f_repeat}}
    pub fn f_revision(&self)->&crate::public_types::port_persistence_9bd9be942821::T_ShortcutRevision{&self.f_revision}
    pub fn f_kind(&self)->&crate::public_types::S_5c280682393d05a86bc89cdf9daec118e424eeadfb6a4b2668335c979d0e84c3{&self.f_kind}
    pub fn f_frameName(&self)->&crate::wire::WireText{&self.f_frameName}
    pub fn f_code(&self)->&crate::wire::WireText{&self.f_code}
    pub fn f_secondCode(&self)->&super::MaybeMissing<crate::wire::WireText>{&self.f_secondCode}
    pub fn f_control(&self)->&bool{&self.f_control}
    pub fn f_alt(&self)->&bool{&self.f_alt}
    pub fn f_shift(&self)->&bool{&self.f_shift}
    pub fn f_meta(&self)->&bool{&self.f_meta}
    pub fn f_repeat(&self)->&bool{&self.f_repeat}
}

#[derive(Clone)] pub enum U_DesktopShortcutInput_0 { V0(crate::public_types::port_native_1cad0a76e2a9::N_DesktopShortcutInput_1), V1(crate::public_types::port_native_1cad0a76e2a9::N_DesktopShortcutInput_2) }

pub enum R_U_DesktopShortcutInput_0 { V0(super::Snapshot<crate::public_types::port_native_1cad0a76e2a9::Z_N_DesktopShortcutInput_1>), V1(super::Snapshot<crate::public_types::port_native_1cad0a76e2a9::Z_N_DesktopShortcutInput_2>) }

pub type T_DesktopShortcutInput = crate::public_types::port_native_1cad0a76e2a9::U_DesktopShortcutInput_0;

