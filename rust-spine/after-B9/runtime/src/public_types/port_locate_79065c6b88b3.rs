#![allow(non_snake_case,non_camel_case_types,dead_code)]

pub type T_EnginePackageResolver = super::NativeCallable<super::Unknown, (crate::wire::WireText,), Vec<super::Unknown>, crate::wire::WireText>;

struct B_N_KitModuleResolution_1 {
    identity: std::rc::Rc<()>,
    f_kind: crate::public_types::S_c12b1f9c33ad9b9accab52fa75f855cad39cd5251971d4bf7b776cd19bb1b200,
    f_entry: crate::wire::WireText,
    f_resolveEnginePackage: crate::public_types::port_locate_79065c6b88b3::T_EnginePackageResolver,
}
#[derive(Clone)] pub struct N_KitModuleResolution_1(std::rc::Rc<std::cell::RefCell<B_N_KitModuleResolution_1>>);
impl N_KitModuleResolution_1 {
    pub fn new(f_kind: crate::public_types::S_c12b1f9c33ad9b9accab52fa75f855cad39cd5251971d4bf7b776cd19bb1b200, f_entry: crate::wire::WireText, f_resolveEnginePackage: crate::public_types::port_locate_79065c6b88b3::T_EnginePackageResolver)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_KitModuleResolution_1{identity: std::rc::Rc::new(()), f_kind, f_entry, f_resolveEnginePackage})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_kind(&self)->crate::public_types::S_c12b1f9c33ad9b9accab52fa75f855cad39cd5251971d4bf7b776cd19bb1b200{self.0.borrow().f_kind.clone()}
    pub fn f_entry(&self)->crate::wire::WireText{self.0.borrow().f_entry.clone()}
    pub fn f_resolveEnginePackage(&self)->crate::public_types::port_locate_79065c6b88b3::T_EnginePackageResolver{self.0.borrow().f_resolveEnginePackage.clone()}
}

struct B_N_KitModuleResolution_2 {
    identity: std::rc::Rc<()>,
    f_kind: crate::public_types::S_ce5ddeb111be91a32c8d2a395d7a1d6a167434e10c86a8f0660f02e7da24a467,
    f_error: super::Unknown,
}
#[derive(Clone)] pub struct N_KitModuleResolution_2(std::rc::Rc<std::cell::RefCell<B_N_KitModuleResolution_2>>);
impl N_KitModuleResolution_2 {
    pub fn new(f_kind: crate::public_types::S_ce5ddeb111be91a32c8d2a395d7a1d6a167434e10c86a8f0660f02e7da24a467, f_error: super::Unknown)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_KitModuleResolution_2{identity: std::rc::Rc::new(()), f_kind, f_error})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_kind(&self)->crate::public_types::S_ce5ddeb111be91a32c8d2a395d7a1d6a167434e10c86a8f0660f02e7da24a467{self.0.borrow().f_kind.clone()}
    pub fn f_error(&self)->super::Unknown{self.0.borrow().f_error.clone()}
}

#[derive(Clone)] pub enum U_KitModuleResolution_0 { V0(crate::public_types::port_locate_79065c6b88b3::N_KitModuleResolution_1), V1(crate::public_types::port_locate_79065c6b88b3::N_KitModuleResolution_2) }

pub type T_KitModuleResolution = crate::public_types::port_locate_79065c6b88b3::U_KitModuleResolution_0;

